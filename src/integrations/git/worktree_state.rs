use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use super::{build_command, git_path, path_from_git, run_capturing_bytes, RealGitClient};
use crate::domain::worktree::{WorktreeEntry, WorktreeList};
use crate::domain::worktree_state::{DirtyPaths, Operation, WorktreeState};

/// How much of `git status` an inspection collects
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StatusMode {
    /// Registry and operation state only
    Skip,
    /// Status as `git status` reports it, so `submodule.<name>.ignore` applies
    Reported,
    /// Status that also counts submodule changes the user configured Git to ignore, for
    /// deciding whether a worktree can be reused
    Strict,
}

/// Upper bound on concurrent `git status` runs: more only contend for the disk
const MAX_WORKERS: usize = 8;

pub fn inspect(list: &mut WorktreeList, repo: &Path, status: StatusMode) {
    inspect_where(list, repo, status, |_| true);
}

/// Inspect only the entries `wanted` accepts.
///
/// The others keep whatever state they had, from the registry or an earlier pass. Callers use it
/// so a command pays for the worktrees it reads, not for every worktree.
pub fn inspect_where(
    list: &mut WorktreeList,
    repo: &Path,
    status: StatusMode,
    wanted: impl Fn(&WorktreeEntry) -> bool + Sync,
) {
    let common = common_directory(repo);
    let inspect_one = |index: usize, entry: &mut WorktreeEntry| {
        // Only the registry's locked and prunable survive: a second pass starts from nothing
        entry.state = WorktreeState {
            locked: entry.state.locked.take(),
            prunable: entry.state.prunable.take(),
            ..WorktreeState::default()
        };
        let result = common
            .as_ref()
            .map_err(|error| anyhow::anyhow!("{error:#}"))
            .and_then(|common| inspect_entry(entry, common, status, index == 0));
        if let Err(error) = result {
            entry.state.error = Some(format!("{error:#}"));
        }
    };
    let mut selected: Vec<_> = list
        .entries_mut()
        .iter_mut()
        .enumerate()
        .filter(|(_, entry)| wanted(entry))
        .collect();
    let workers = std::thread::available_parallelism()
        .map_or(1, std::num::NonZero::get)
        .clamp(1, MAX_WORKERS)
        .min(selected.len());
    if workers <= 1 {
        for (index, entry) in &mut selected {
            inspect_one(*index, entry);
        }
        return;
    }
    // Workers pull the next entry, so one slow worktree does not hold up the rest
    let queue = Mutex::new(selected.into_iter());
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| loop {
                let next = queue.lock().map_or(None, |mut queue| queue.next());
                let Some((index, entry)) = next else { break };
                inspect_one(index, entry);
            });
        }
    });
}

fn common_directory(path: &Path) -> Result<PathBuf> {
    let common = RealGitClient::common_git_dir(path)?;
    path.join(common)
        .canonicalize()
        .context("Failed to resolve repository identity")
}

/// What `git rev-parse` says a worktree directory belongs to
struct Identity {
    directory: PathBuf,
    common: PathBuf,
    toplevel: PathBuf,
    git_dir: PathBuf,
}

impl Identity {
    fn read(directory: &Path) -> Result<Self> {
        let mut command = build_command(Some(directory));
        command.args([
            "rev-parse",
            "--git-common-dir",
            "--show-toplevel",
            "--absolute-git-dir",
        ]);
        let output = run_capturing_bytes(command, "rev-parse")?;
        let output = output.strip_suffix(b"\n").unwrap_or(&output);
        let lines: Vec<_> = output.split(|b| *b == b'\n').collect();
        let [common, toplevel, git_dir] = lines.as_slice() else {
            // A path containing a newline makes the three answers ambiguous in one output
            return Ok(Self {
                directory: directory.to_path_buf(),
                common: git_path(directory, "--git-common-dir")?,
                toplevel: git_path(directory, "--show-toplevel")?,
                git_dir: git_path(directory, "--absolute-git-dir")?,
            });
        };
        Ok(Self {
            directory: directory.to_path_buf(),
            common: path_from_git(common)?,
            toplevel: path_from_git(toplevel)?,
            git_dir: path_from_git(git_dir)?,
        })
    }

    fn common(&self) -> Result<PathBuf> {
        self.directory
            .join(&self.common)
            .canonicalize()
            .context("Failed to resolve repository identity")
    }
}

fn inspect_entry(
    entry: &mut WorktreeEntry,
    common: &Path,
    status_mode: StatusMode,
    main: bool,
) -> Result<()> {
    let path = Path::new(&entry.path);
    match path.metadata() {
        Ok(metadata) if metadata.is_dir() => {}
        Ok(_) => bail!("Registered worktree path is not a directory"),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            entry.state.missing = true;
            return Ok(());
        }
        Err(error) => return Err(error).context("Failed to inspect worktree path"),
    }
    let identity = Identity::read(path)?;
    if identity.common()? != common {
        bail!("Registered worktree belongs to a different repository");
    }
    if identity.toplevel.canonicalize()? != path.canonicalize()? {
        bail!("Registered path is not the repository worktree root");
    }
    let git_dir = if main {
        let admin = identity.git_dir.canonicalize()?;
        if admin != common {
            bail!("Main worktree administration identity changed");
        }
        admin
    } else {
        RealGitClient::verify_linked_git_dir(path, &identity.git_dir)?
    };
    let has = |name: &str| git_dir.join(name).try_exists();
    let operation = if has("rebase-merge")? {
        Some(Operation::Rebase)
    } else if has("rebase-apply")? {
        Some(if has("rebase-apply/applying")? {
            Operation::Am
        } else {
            Operation::Rebase
        })
    } else if has("MERGE_HEAD")? {
        Some(Operation::Merge)
    } else if has("BISECT_LOG")? {
        Some(Operation::Bisect)
    } else if has("CHERRY_PICK_HEAD")? {
        Some(Operation::CherryPick)
    } else if has("REVERT_HEAD")? {
        Some(Operation::Revert)
    } else {
        None
    };
    entry.state.operation = operation;
    entry.state.operation_branch = match operation {
        Some(Operation::Rebase) => {
            let directory = if has("rebase-merge")? {
                "rebase-merge"
            } else {
                "rebase-apply"
            };
            match read_line(&git_dir.join(directory).join("head-name"))? {
                None => None,
                Some(head) if head == "detached HEAD" => None,
                Some(head) => {
                    let branch = head
                        .strip_prefix("refs/heads/")
                        .filter(|branch| !branch.is_empty() && !branch.starts_with('-'))
                        .context("Invalid rebase branch metadata")?;
                    let mut command = build_command(Some(path));
                    command.args(["check-ref-format", &head]);
                    run_capturing_bytes(command, "check-ref-format")?;
                    Some(branch.to_string())
                }
            }
        }
        Some(Operation::Bisect) => match read_line(&git_dir.join("BISECT_START"))? {
            Some(branch) if !is_object_id(&branch) && local_branch_exists(path, &branch)? => {
                Some(branch)
            }
            _ => None,
        },
        _ => None,
    };
    if status_mode != StatusMode::Skip {
        let mut cmd = build_command(Some(path));
        // No --no-optional-locks: saving the refreshed index keeps the next listing fast
        cmd.args([
            "status",
            "--porcelain=v2",
            "--branch",
            "-z",
            "--untracked-files=normal",
        ]);
        if status_mode == StatusMode::Strict {
            cmd.arg("--ignore-submodules=none");
        }
        let status = parse_status(&run_capturing_bytes(cmd, "status")?)?;
        entry.state.dirty = Some(status.dirty.total > 0);
        entry.state.dirty_paths = status.dirty;
        entry.state.upstream = status.upstream;
        entry.state.ahead = status.ahead;
        entry.state.behind = status.behind;
    }
    Ok(())
}

fn read_line(path: &Path) -> Result<Option<String>> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(error).with_context(|| format!("Failed to read {}", path.display()))
        }
    };
    let line = text.strip_suffix('\n').unwrap_or(&text);
    if line.is_empty() || line.bytes().any(|b| matches!(b, b'\n' | b'\r' | 0)) {
        bail!("Invalid operation branch metadata: {}", path.display());
    }
    Ok(Some(line.to_string()))
}

fn local_branch_exists(path: &Path, branch: &str) -> Result<bool> {
    let mut cmd = build_command(Some(path));
    let output = cmd
        .args([
            "show-ref",
            "--verify",
            "--quiet",
            &format!("refs/heads/{branch}"),
        ])
        .output()?;
    match output.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => bail!(
            "Failed to verify operation branch: {}",
            String::from_utf8_lossy(&output.stderr)
        ),
    }
}

fn is_object_id(value: &str) -> bool {
    matches!(value.len(), 40 | 64) && value.bytes().all(|b| b.is_ascii_hexdigit())
}

#[derive(Default)]
struct Status {
    dirty: DirtyPaths,
    upstream: Option<String>,
    ahead: Option<u64>,
    behind: Option<u64>,
}

/// A record as `git status --short` writes it: the two status letters, then the path
fn short_entry(record: &[u8]) -> String {
    let (letters, path) = match record[0] {
        b'?' => ("??".to_string(), &record[2..]),
        kind => {
            let fields_needed = if kind == b'1' {
                9
            } else if kind == b'2' {
                10
            } else {
                11
            };
            let letters: String = record[2..4]
                .iter()
                .map(|b| if *b == b'.' { ' ' } else { char::from(*b) })
                .collect();
            let path = record
                .splitn(fields_needed, |b| *b == b' ')
                .last()
                .unwrap_or_default();
            (letters, path)
        }
    };
    let path: String = String::from_utf8_lossy(path)
        .chars()
        .flat_map(|c| {
            if c.is_control() {
                c.escape_default().collect::<Vec<_>>()
            } else {
                vec![c]
            }
        })
        .collect();
    format!("{letters} {path}")
}

fn parse_status(bytes: &[u8]) -> Result<Status> {
    if !bytes.ends_with(&[0]) {
        bail!("Malformed Git status output: missing NUL terminator");
    }
    let mut result = Status::default();
    let mut oid = false;
    let mut head = false;
    let mut fields = bytes.split(|b| *b == 0).peekable();
    while let Some(field) = fields.next() {
        if field.is_empty() && fields.peek().is_none() {
            break;
        }
        if field.starts_with(b"# ") {
            let text = std::str::from_utf8(field).context("Invalid Git status header")?;
            let (key, value) = text[2..]
                .split_once(' ')
                .unwrap_or_else(|| (&text[2..], ""));
            match key {
                "branch.oid" => {
                    if oid || (value != "(initial)" && !is_object_id(value)) {
                        bail!("Malformed Git status object ID");
                    }
                    oid = true;
                }
                "branch.head" => {
                    if head || value.is_empty() || value.bytes().any(|b| b.is_ascii_whitespace()) {
                        bail!("Malformed Git status branch");
                    }
                    head = true;
                }
                "branch.upstream" => {
                    if result.upstream.is_some()
                        || value.is_empty()
                        || value.bytes().any(|b| b.is_ascii_whitespace())
                    {
                        bail!("Malformed Git status upstream");
                    }
                    result.upstream = Some(value.to_string());
                }
                "branch.ab" => {
                    if result.ahead.is_some() {
                        bail!("Duplicate Git status divergence");
                    }
                    let (ahead, behind) = value
                        .split_once(' ')
                        .context("Malformed Git status divergence")?;
                    result.ahead = Some(
                        ahead
                            .strip_prefix('+')
                            .context("Malformed Git status ahead count")?
                            .parse()?,
                    );
                    result.behind = Some(
                        behind
                            .strip_prefix('-')
                            .context("Malformed Git status behind count")?
                            .parse()?,
                    );
                }
                _ => {}
            }
        } else {
            let fields_needed = match field.first() {
                Some(b'1') => 9,
                Some(b'2') => 10,
                Some(b'u') => 11,
                Some(b'?' | b'!') => 2,
                _ => bail!("Malformed Git status record"),
            };
            if field.get(1) != Some(&b' ')
                || field.splitn(fields_needed, |b| *b == b' ').count() != fields_needed
                || field
                    .splitn(fields_needed, |b| *b == b' ')
                    .last()
                    .is_none_or(<[u8]>::is_empty)
            {
                bail!("Malformed Git status record");
            }
            if field[0] == b'2' {
                // A rename's source filename may resemble a branch header but is still path data.
                if fields.next().is_none_or(<[u8]>::is_empty) {
                    bail!("Missing Git status rename source");
                }
            }
            if field[0] != b'!' {
                result.dirty.push_with(|| short_entry(field));
            }
        }
    }
    if !oid || !head || (result.ahead.is_some() && result.upstream.is_none()) {
        bail!("Incomplete Git status branch headers");
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADERS: &[u8] =
        b"# branch.oid 0000000000000000000000000000000000000000\0# branch.head main\0";

    fn status(records: &[&[u8]]) -> Status {
        let mut bytes = HEADERS.to_vec();
        for record in records {
            bytes.extend_from_slice(record);
            bytes.push(0);
        }
        parse_status(&bytes).unwrap()
    }

    #[test]
    fn dirty_entries_read_like_short_status() {
        let result = status(&[
            b"1 .M N... 100644 100644 100644 aaaa bbbb dir/with space.rs",
            b"1 A. N... 000000 100644 100644 aaaa bbbb added",
            b"2 R. N... 100644 100644 100644 aaaa bbbb R100 renamed\0old",
            b"u UU N... 100644 100644 100644 100644 aaaa bbbb cccc conflict",
            b"? new\x01file",
            b"! ignored",
        ]);
        assert_eq!(result.dirty.total, 5);
        assert_eq!(
            result.dirty.first,
            [
                " M dir/with space.rs",
                "A  added",
                "R  renamed",
                "UU conflict",
                "?? new\\u{1}file",
            ]
        );
    }

    #[test]
    fn only_the_first_entries_are_kept_but_all_are_counted() {
        let records: Vec<Vec<u8>> = (0..8).map(|i| format!("? file{i}").into_bytes()).collect();
        let refs: Vec<&[u8]> = records.iter().map(Vec::as_slice).collect();
        let result = status(&refs);
        assert_eq!(result.dirty.total, 8);
        assert_eq!(result.dirty.first.len(), DirtyPaths::SHOWN);
        assert_eq!(
            result.dirty.summary().lines().last(),
            Some("  ... and 3 more")
        );
    }

    #[test]
    fn ignored_files_alone_leave_the_worktree_clean() {
        let result = status(&[b"! ignored"]);
        assert_eq!(result.dirty.total, 0);
        assert_eq!(result.dirty.summary(), "");
    }
}
