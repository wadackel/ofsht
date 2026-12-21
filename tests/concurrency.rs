#![cfg(unix)]
#![allow(deprecated)]

//! `switch`, `rm`, `add` and `create` hold a repository lock around their checks and the
//! change they guard. Each test holds that lock itself, makes the competing change while
//! ofsht waits, then releases it, so the outcome does not depend on timing.

use assert_fs::TempDir;
use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const WAITING: &str = "Waiting for another ofsht command";
const DEADLINE: Duration = Duration::from_secs(30);

struct Fixture {
    temp: TempDir,
    repo: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let temp = TempDir::new().unwrap();
        let repo = temp.path().canonicalize().unwrap().join("repo");
        std::fs::create_dir(&repo).unwrap();
        let f = Self { temp, repo };
        f.git(&f.repo, &["init", "-qb", "main"]);
        std::fs::write(f.repo.join("file"), "base\n").unwrap();
        f.git(&f.repo, &["add", "."]);
        f.git(&f.repo, &["commit", "-qm", "base"]);
        let config = f.temp.path().join("config/ofsht");
        std::fs::create_dir_all(&config).unwrap();
        std::fs::write(
            config.join("config.toml"),
            "[integration.zoxide]\nenabled=false\n",
        )
        .unwrap();
        f
    }
    fn command(&self, program: &Path, dir: &Path) -> Command {
        let mut cmd = Command::new(program);
        cmd.current_dir(dir)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "t")
            .env("GIT_AUTHOR_EMAIL", "t@t")
            .env("GIT_COMMITTER_NAME", "t")
            .env("GIT_COMMITTER_EMAIL", "t@t")
            .env("HOME", self.temp.path())
            .env("XDG_CONFIG_HOME", self.temp.path().join("config"))
            .env_remove("TMUX")
            .env_remove("COMPLETE")
            .stdin(Stdio::null());
        cmd
    }
    fn git(&self, dir: &Path, args: &[&str]) -> String {
        let out = self
            .command(Path::new("git"), dir)
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    }
    fn worktree(&self, name: &str, args: &[&str]) -> PathBuf {
        let path = self
            .repo
            .parent()
            .unwrap()
            .join("repo-worktrees")
            .join(name);
        let mut full = vec!["worktree", "add", "-q"];
        full.extend_from_slice(args);
        full.push(path.to_str().unwrap());
        self.git(&self.repo, &full);
        path
    }
    fn config(&self, extra: &str) {
        std::fs::write(
            self.temp.path().join("config/ofsht/config.toml"),
            format!("[integration.zoxide]\nenabled=false\n{extra}"),
        )
        .unwrap();
    }
    fn ofsht(&self, args: &[&str]) -> Command {
        let mut cmd = self.command(&assert_cmd::cargo::cargo_bin("ofsht"), &self.repo);
        cmd.args(["--color", "never"]).args(args);
        cmd
    }
    /// Take the lock ofsht takes, as another ofsht process would hold it
    fn hold_lock(&self) -> File {
        let file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.repo.join(".git/ofsht.lock"))
            .unwrap();
        file.lock().unwrap();
        file
    }
    fn branches_checked_out(&self, branch: &str) -> usize {
        let line = format!("branch refs/heads/{branch}");
        self.git(&self.repo, &["worktree", "list", "--porcelain"])
            .lines()
            .filter(|l| *l == line)
            .count()
    }
}

/// A child ofsht whose stderr is read line by line as it arrives
struct Running {
    child: Child,
    lines: mpsc::Receiver<String>,
    seen: Vec<String>,
}

impl Running {
    fn spawn(mut cmd: Command) -> Self {
        let mut child = cmd
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let stderr = child.stderr.take().unwrap();
        let (tx, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stderr).lines() {
                if tx.send(line.unwrap()).is_err() {
                    break;
                }
            }
        });
        Self {
            child,
            lines,
            seen: Vec::new(),
        }
    }
    /// Block until a stderr line contains `text`, failing after the deadline
    fn wait_for_line(&mut self, text: &str) {
        let end = Instant::now() + DEADLINE;
        loop {
            let left = end.saturating_duration_since(Instant::now());
            let Ok(line) = self.lines.recv_timeout(left) else {
                let _ = self.child.kill();
                panic!(
                    "no line containing {text:?}; stderr so far: {:?}",
                    self.seen
                );
            };
            let found = line.contains(text);
            self.seen.push(line);
            if found {
                return;
            }
        }
    }
    /// Wait for exit, failing after the deadline, and return stdout and all of stderr
    fn finish(mut self) -> (Output, String) {
        let end = Instant::now() + DEADLINE;
        let status = loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                break status;
            }
            if Instant::now() > end {
                let _ = self.child.kill();
                panic!("ofsht did not exit; stderr so far: {:?}", self.seen);
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        let mut stdout = Vec::new();
        self.child
            .stdout
            .take()
            .unwrap()
            .read_to_end(&mut stdout)
            .unwrap();
        self.seen.extend(self.lines.iter());
        let stderr = self.seen.join("\n");
        (
            Output {
                status,
                stdout,
                stderr: stderr.clone().into_bytes(),
            },
            stderr,
        )
    }
}

#[test]
fn switch_waiting_for_the_lock_goes_to_a_checkout_made_meanwhile() {
    let f = Fixture::new();
    let slot1 = f.worktree("slot-1", &["--detach"]);
    let slot2 = f.worktree("slot-2", &["--detach"]);
    f.git(&f.repo, &["branch", "feat"]);

    let lock = f.hold_lock();
    let mut run = Running::spawn(f.ofsht(&["switch", "feat", "--in", "slot-1"]));
    run.wait_for_line(WAITING);
    // Another process switches a different worktree to the branch while this one waits
    f.git(&slot2, &["switch", "-q", "feat"]);
    drop(lock);
    let (out, stderr) = run.finish();

    assert!(out.status.success(), "{stderr}");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        format!("{}\n", slot2.display())
    );
    assert_eq!(f.branches_checked_out("feat"), 1);
    assert_eq!(
        f.git(&slot1, &["rev-parse", "--abbrev-ref", "HEAD"]).trim(),
        "HEAD"
    );
}

#[test]
fn switch_waiting_for_the_lock_refuses_a_worktree_changed_meanwhile() {
    let f = Fixture::new();
    let slot1 = f.worktree("slot-1", &["--detach"]);
    f.git(&f.repo, &["branch", "feat"]);

    let lock = f.hold_lock();
    let mut run = Running::spawn(f.ofsht(&["switch", "feat", "--in", "slot-1"]));
    run.wait_for_line(WAITING);
    f.git(&slot1, &["switch", "-q", "-c", "other"]);
    drop(lock);
    let (out, stderr) = run.finish();

    assert!(!out.status.success());
    assert!(out.stdout.is_empty());
    assert!(stderr.contains("branch or HEAD changed"), "{stderr}");
    assert_eq!(f.branches_checked_out("feat"), 0);
}

#[test]
fn rm_waiting_for_the_lock_reports_a_worktree_removed_meanwhile() {
    let f = Fixture::new();
    let slot = f.worktree("slot-5", &["-b", "slot-5"]);

    let lock = f.hold_lock();
    let mut run = Running::spawn(f.ofsht(&["rm", "slot-5"]));
    run.wait_for_line(WAITING);
    f.git(&f.repo, &["worktree", "remove", slot.to_str().unwrap()]);
    f.git(&f.repo, &["branch", "-d", "slot-5"]);
    drop(lock);
    let (out, stderr) = run.finish();

    assert!(!out.status.success());
    assert!(stderr.contains("Worktree not found: slot-5"), "{stderr}");
    assert!(!stderr.contains("Removed"), "{stderr}");
    assert!(!stderr.contains("Kept branch"), "{stderr}");
}

#[test]
fn rm_removes_nothing_before_it_has_the_lock() {
    let f = Fixture::new();
    f.worktree("slot-5", &["-b", "slot-5"]);

    let lock = f.hold_lock();
    let mut run = Running::spawn(f.ofsht(&["rm", "slot-5"]));
    run.wait_for_line(WAITING);
    // Nothing is removed while another command holds the lock
    assert_eq!(f.branches_checked_out("slot-5"), 1);
    drop(lock);
    let (out, stderr) = run.finish();

    assert!(out.status.success(), "{stderr}");
    assert!(stderr.contains("Deleted branch: slot-5"), "{stderr}");
    assert_eq!(f.branches_checked_out("slot-5"), 0);
}

#[test]
fn rm_dry_run_does_not_wait_for_the_lock() {
    let f = Fixture::new();
    f.worktree("slot-5", &["-b", "slot-5"]);

    let _lock = f.hold_lock();
    let (out, stderr) = Running::spawn(f.ofsht(&["rm", "--dry-run", "slot-5"])).finish();

    assert!(out.status.success(), "{stderr}");
    assert!(!stderr.contains(WAITING), "{stderr}");
    assert!(stderr.contains("Would remove"), "{stderr}");
}

fn bin() -> String {
    let path = assert_cmd::cargo::cargo_bin("ofsht");
    format!("'{}'", path.display().to_string().replace('\'', "'\\''"))
}

#[test]
fn delete_hook_that_runs_ofsht_rm_passes_through_the_lock() {
    let f = Fixture::new();
    f.worktree("slot-a", &["-b", "slot-a"]);
    f.worktree("slot-b", &["-b", "slot-b"]);
    let hook = format!(
        "test \"$OFSHT_WORKTREE_NAME\" != slot-a || {} --color never rm slot-b",
        bin()
    );
    f.config(&format!(
        "[hooks.delete]\nrun=[{}]\n",
        serde_json::to_string(&hook).unwrap()
    ));

    let (out, stderr) = Running::spawn(f.ofsht(&["rm", "slot-a"])).finish();

    assert!(out.status.success(), "{stderr}");
    assert!(!stderr.contains(WAITING), "{stderr}");
    assert!(stderr.contains("Removed slot-a"), "{stderr}");
    assert_eq!(f.branches_checked_out("slot-a"), 0);
    assert_eq!(f.branches_checked_out("slot-b"), 0);
}

#[test]
fn post_checkout_hook_that_runs_ofsht_passes_through_the_lock() {
    let f = Fixture::new();
    f.worktree("slot-a", &["--detach"]);
    let slot_b = f.worktree("slot-b", &["-b", "slot-b"]);
    f.git(&f.repo, &["branch", "feat"]);
    let hook = f.repo.join(".git/hooks/post-checkout");
    std::fs::write(
        &hook,
        format!(
            "#!/bin/sh\n[ -d '{}' ] || exit 0\n{} --color never rm slot-b\n",
            slot_b.display(),
            bin()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&hook, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();

    let (out, stderr) = Running::spawn(f.ofsht(&["switch", "feat", "--in", "slot-a"])).finish();

    assert!(out.status.success(), "{stderr}");
    assert!(!stderr.contains(WAITING), "{stderr}");
    assert_eq!(f.branches_checked_out("feat"), 1);
    assert_eq!(f.branches_checked_out("slot-b"), 0);
}

#[test]
fn marker_of_a_finished_holder_does_not_pass_through_the_lock() {
    let f = Fixture::new();
    f.worktree("slot-5", &["-b", "slot-5"]);
    // A process that inherited the marker and outlived the run that set it
    let mut gone = Command::new("true").spawn().unwrap();
    let pid = gone.id();
    gone.wait().unwrap();
    let common = f.repo.join(".git").canonicalize().unwrap();
    let mut cmd = f.ofsht(&["rm", "slot-5"]);
    cmd.env(
        "OFSHT_REPO_LOCK_HELD",
        format!("{pid}:{}", common.display()),
    );

    let lock = f.hold_lock();
    let mut run = Running::spawn(cmd);
    run.wait_for_line(WAITING);
    drop(lock);
    let (out, stderr) = run.finish();

    assert!(out.status.success(), "{stderr}");
    assert_eq!(f.branches_checked_out("slot-5"), 0);
}

#[test]
fn marker_of_a_running_holder_passes_through_the_lock() {
    let f = Fixture::new();
    f.worktree("slot-5", &["-b", "slot-5"]);
    let common = f.repo.join(".git").canonicalize().unwrap();
    let mut cmd = f.ofsht(&["rm", "slot-5"]);
    // This test holds the lock, as the run that started a hook would
    cmd.env(
        "OFSHT_REPO_LOCK_HELD",
        format!("{}:{}", std::process::id(), common.display()),
    );

    let _lock = f.hold_lock();
    let (out, stderr) = Running::spawn(cmd).finish();

    assert!(out.status.success(), "{stderr}");
    assert!(!stderr.contains(WAITING), "{stderr}");
    assert_eq!(f.branches_checked_out("slot-5"), 0);
}

#[test]
fn add_creates_nothing_before_it_has_the_lock() {
    let f = Fixture::new();
    let sibling = f.worktree("feat/a/b", &["-b", "feat/a/b"]);
    let parent = sibling.parent().unwrap().to_path_buf();

    let lock = f.hold_lock();
    let mut run = Running::spawn(f.ofsht(&["add", "feat/a/c"]));
    run.wait_for_line(WAITING);
    assert!(!parent.join("c").exists());
    assert_eq!(f.git(&f.repo, &["branch", "--list", "feat/a/c"]), "");
    // What a concurrent rm does under the lock: remove the sibling, then its empty parent
    f.git(&f.repo, &["worktree", "remove", sibling.to_str().unwrap()]);
    std::fs::remove_dir(&parent).unwrap();
    drop(lock);
    let (out, stderr) = run.finish();

    assert!(out.status.success(), "{stderr}");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        format!("{}\n", parent.join("c").display())
    );
    assert_eq!(f.branches_checked_out("feat/a/c"), 1);
}

#[test]
fn add_waiting_for_the_lock_refuses_a_branch_checked_out_meanwhile() {
    let f = Fixture::new();

    let lock = f.hold_lock();
    let mut run = Running::spawn(f.ofsht(&["add", "feat"]));
    run.wait_for_line(WAITING);
    // Another run creates the branch and its worktree while this one waits
    f.worktree("other", &["-b", "feat"]);
    drop(lock);
    let (out, stderr) = run.finish();

    assert!(!out.status.success());
    assert!(out.stdout.is_empty());
    assert!(
        stderr.contains("Branch feat is already checked out in other"),
        "{stderr}"
    );
    assert_eq!(f.branches_checked_out("feat"), 1);
}

#[test]
fn create_creates_nothing_before_it_has_the_lock() {
    let f = Fixture::new();

    let lock = f.hold_lock();
    let mut run = Running::spawn(f.ofsht(&["create", "feat"]));
    run.wait_for_line(WAITING);
    assert_eq!(f.git(&f.repo, &["branch", "--list", "feat"]), "");
    drop(lock);
    let (out, stderr) = run.finish();

    assert!(out.status.success(), "{stderr}");
    assert_eq!(f.branches_checked_out("feat"), 1);
}

#[test]
fn create_hook_that_runs_ofsht_rm_does_not_wait() {
    for command in ["add", "create"] {
        create_hook_runs_ofsht_rm_without_waiting(command);
    }
}

fn create_hook_runs_ofsht_rm_without_waiting(command: &str) {
    let f = Fixture::new();
    f.worktree("slot-b", &["-b", "slot-b"]);
    f.worktree("slot-c", &["-b", "slot-c"]);
    // The second hook drops the marker, as a process that does not inherit the environment
    // would: it waits, and so hangs, if the command still holds the lock while its hooks run
    let hooks = [
        format!("{} --color never rm slot-b", bin()),
        format!(
            "env -u OFSHT_REPO_LOCK_HELD {} --color never rm slot-c",
            bin()
        ),
    ];
    f.config(&format!(
        "[hooks.create]\nrun={}\n",
        serde_json::to_string(&hooks).unwrap()
    ));

    let (out, stderr) = Running::spawn(f.ofsht(&["--verbose", command, "feat"])).finish();

    assert!(out.status.success(), "{command}: {stderr}");
    assert!(!stderr.contains(WAITING), "{command}: {stderr}");
    assert!(stderr.contains("Removed slot-b"), "{command}: {stderr}");
    assert!(stderr.contains("Removed slot-c"), "{command}: {stderr}");
    assert_eq!(f.branches_checked_out("feat"), 1);
    assert_eq!(f.branches_checked_out("slot-b"), 0);
    assert_eq!(f.branches_checked_out("slot-c"), 0);
}

#[test]
fn post_checkout_hook_under_add_that_runs_ofsht_passes_through_the_lock() {
    let f = Fixture::new();
    let slot_b = f.worktree("slot-b", &["-b", "slot-b"]);
    let hook = f.repo.join(".git/hooks/post-checkout");
    std::fs::write(
        &hook,
        format!(
            "#!/bin/sh\n[ -d '{}' ] || exit 0\n{} --color never rm slot-b\n",
            slot_b.display(),
            bin()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&hook, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();

    let (out, stderr) = Running::spawn(f.ofsht(&["add", "feat"])).finish();

    assert!(out.status.success(), "{stderr}");
    assert!(!stderr.contains(WAITING), "{stderr}");
    assert_eq!(f.branches_checked_out("feat"), 1);
    assert_eq!(f.branches_checked_out("slot-b"), 0);
}
