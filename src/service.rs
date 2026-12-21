#![allow(clippy::missing_errors_doc)]
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

use crate::domain::worktree::{
    expand_worktree_path, locked_paths, nesting, worktree_root_from_template, Nesting, WorktreeList,
};
use crate::integrations::git::{GitClient, RemoteTracking};
use crate::integrations::zoxide::ZoxideClient;
use crate::path_utils::{canonicalize_allow_missing, display_path};

/// Request describing where and how to create a worktree.
///
/// Borrow-based: the caller owns `branch` / `repo_root` / `path_template`
/// for the duration of the `WorktreeService::create` call.
pub struct CreateWorktreeRequest<'a> {
    pub branch: &'a str,
    pub start_point: Option<&'a str>,
    pub repo_root: &'a Path,
    /// The worktree the command runs in: `git worktree add` runs there, so `HEAD` and other
    /// per-worktree refs mean what they mean in plain git. `None` falls back to `repo_root`
    pub current_worktree: Option<&'a Path>,
    pub path_template: &'a str,
    pub zoxide_enabled: bool,
    /// `--detach`: `branch` only names the worktree, and no branch is created
    pub detach: bool,
}

/// Worktree service that coordinates git creation and zoxide registration.
///
/// Hook execution is delegated to the caller via the `on_after_git`
/// callback so the service stays free of UI state (`MultiProgress`,
/// color mode, etc.).
pub struct WorktreeService<G, Z>
where
    G: GitClient,
    Z: ZoxideClient,
{
    git_client: G,
    zoxide_client: Z,
}

impl<G, Z> WorktreeService<G, Z>
where
    G: GitClient,
    Z: ZoxideClient,
{
    pub const fn new(git_client: G, zoxide_client: Z) -> Self {
        Self {
            git_client,
            zoxide_client,
        }
    }

    /// Create a worktree from `req`: expand the path template, run
    /// `git worktree add`, invoke `on_after_git` (typically to execute
    /// user hooks), then register with zoxide when enabled.
    ///
    /// `lock` (the repository lock) is held through the checks, the branch, `git worktree add`
    /// and the removal of a branch it failed to use, then handed to `on_after_git`, which
    /// releases it before anything that can run long, such as hooks.
    ///
    /// Returns the worktree path the service computed (the same value
    /// passed to `on_after_git`). No canonicalization is performed; the
    /// caller is responsible for normalization at any output boundary.
    pub fn create<L, F>(
        &self,
        req: &CreateWorktreeRequest<'_>,
        lock: L,
        on_after_git: F,
    ) -> Result<PathBuf>
    where
        F: FnOnce(&Path, L) -> Result<()>,
    {
        let worktree_path = expand_worktree_path(req.path_template, req.repo_root, req.branch)
            .context(
                "Failed to expand worktree path: repository name or home directory unavailable",
            )?;

        let dir = req.current_worktree.unwrap_or(req.repo_root);
        if req.detach {
            // Without a branch, git no longer checks the name, and it becomes a path as given.
            // `--branch` expands `@{-N}` before checking, so the name must come back unchanged
            let invalid = || format!("Invalid worktree name: {:?}", req.branch);
            let checked = self
                .git_client
                .run(&["check-ref-format", "--branch", req.branch], Some(dir))
                .with_context(invalid)?;
            if checked.trim_end_matches('\n') != req.branch {
                anyhow::bail!(invalid());
            }
        }
        let branch_existed = if req.detach {
            false
        } else {
            check_branch_name(&self.git_client, req.branch, req.repo_root)?;
            self.git_client
                .branch_exists(req.branch, Some(req.repo_root))?
        };
        let porcelain = self.git_client.list_worktrees(Some(req.repo_root))?;
        let list = WorktreeList::parse(&porcelain, None);
        if req.start_point.is_none() && !req.detach {
            if branch_existed {
                refuse_branch_in_use(req, &porcelain, &list)?;
            } else {
                match self.git_client.remote_tracking(req.branch, Some(req.repo_root)) {
                    Some(RemoteTracking::Branch(branch)) => anyhow::bail!(
                        "{name} is a remote-tracking branch; use 'ofsht add {branch} {name}' to track it",
                        name = req.branch
                    ),
                    Some(RemoteTracking::Symbolic) => anyhow::bail!(
                        "{} is a symbolic remote ref, not a branch name",
                        req.branch
                    ),
                    None => {}
                }
            }
        }
        refuse_nesting(req, &worktree_path, &list)?;

        if req.detach {
            self.git_client
                .create_detached_worktree(&worktree_path, req.start_point, Some(dir))?;
        } else if let Some(commit) = (!branch_existed)
            .then(|| self.new_branch_commit(req.start_point, dir))
            .flatten()
        {
            let created = CreatedBranch {
                commit,
                owns_config: self.branch_config_absent(req.branch, req.repo_root),
            };
            // The branch first, apart from the worktree: when `worktree add -b` fails, a branch
            // left behind may be another `ofsht add` running at the same time
            self.git_client
                .create_branch(req.branch, req.start_point, Some(dir))?;
            if let Err(err) =
                self.git_client
                    .create_worktree(req.branch, &worktree_path, None, Some(dir))
            {
                return Err(self.discard_created_branch(req, &worktree_path, &created, err));
            }
        } else {
            // An existing branch, or a start that does not resolve to a commit (an unborn
            // repository, which `worktree add -b` turns into an orphan branch)
            self.git_client.create_worktree(
                req.branch,
                &worktree_path,
                req.start_point,
                Some(dir),
            )?;
        }

        on_after_git(&worktree_path, lock)?;

        if req.zoxide_enabled {
            self.zoxide_client.add(&worktree_path)?;
        }

        Ok(worktree_path)
    }

    /// The commit a new branch from `start_point` (or `HEAD`) in `dir` points to
    fn new_branch_commit(&self, start_point: Option<&str>, dir: &Path) -> Option<String> {
        let start = format!("{}^{{commit}}", start_point.unwrap_or("HEAD"));
        self.git_client
            .run(&["rev-parse", "--verify", "--quiet", &start], Some(dir))
            .ok()
            .map(|out| out.trim().to_string())
    }

    /// Whether the repository's own config has no `branch.<name>.*` key, read as false on error
    fn branch_config_absent(&self, name: &str, repo_root: &Path) -> bool {
        let section = format!("branch.{name}");
        // The variable is after the last dot, since a branch name may itself contain dots
        self.git_client
            .run(
                &["config", "--local", "--name-only", "--list"],
                Some(repo_root),
            )
            .is_ok_and(|keys| {
                !keys.lines().any(|key| {
                    key.rsplit_once('.')
                        .is_some_and(|(head, _)| head == section)
                })
            })
    }

    /// After `git worktree add` failed, delete the branch this command created for it, unless a
    /// worktree holds it
    ///
    /// A failing post-checkout hook fails the command after the worktree is in place, and then
    /// the branch is the worktree's and stays; when that cannot be read, nothing is deleted.
    /// `update-ref` with the expected commit rather than `branch -D`, so that a branch moved or
    /// given new commits meanwhile survives.
    fn discard_created_branch(
        &self,
        req: &CreateWorktreeRequest<'_>,
        path: &Path,
        created: &CreatedBranch,
        err: anyhow::Error,
    ) -> anyhow::Error {
        let commit = created.commit.as_str();
        let repo = Some(req.repo_root);
        let Ok(porcelain) = self.git_client.list_worktrees(repo) else {
            return err.context(format!(
                "Kept branch {}: could not list worktrees to see whether one uses it",
                req.branch
            ));
        };
        if WorktreeList::parse(&porcelain, None)
            .entries()
            .iter()
            .any(|entry| entry.branch.as_deref() == Some(req.branch))
        {
            return err.context(format!(
                "git worktree add failed after creating the worktree at {}",
                display_path(&canonicalize_allow_missing(path))
            ));
        }
        let reference = format!("refs/heads/{}", req.branch);
        if self
            .git_client
            .run(&["update-ref", "-d", &reference, commit], repo)
            .is_err()
        {
            return err.context(format!(
                "Kept branch {}: could not delete it at {commit}, where ofsht created it",
                req.branch
            ));
        }
        // An upstream left here would pass to the next branch of that name. Only a section that
        // `git branch` started, since keys set before would be the user's
        if created.owns_config {
            let section = format!("branch.{}", req.branch);
            let _ = self
                .git_client
                .run(&["config", "--remove-section", &section], repo);
        }
        err
    }
}

/// A branch `WorktreeService::create` made for a worktree it has not created yet
struct CreatedBranch {
    /// The commit the branch was made at
    commit: String,
    /// Whether the repository had no `branch.<name>.*` config before the branch was made
    owns_config: bool,
}

/// Fail unless `name` can be the name of a new branch, which ofsht can also address
///
/// `@` names the main worktree in ofsht, and a leading `-` would reach git as an option.
/// `refs/heads/<name>` rather than `--branch`, which would expand `@{-N}` instead of refusing it.
pub fn check_branch_name(git: &impl GitClient, name: &str, dir: &Path) -> Result<()> {
    let invalid = || anyhow::anyhow!("Invalid branch name: {name:?}");
    if name.starts_with('-') || matches!(name, "@" | "HEAD") {
        return Err(invalid());
    }
    // check-ref-format reports nothing on stderr, so git's error would add only noise
    git.run(
        &["check-ref-format", &format!("refs/heads/{name}")],
        Some(dir),
    )
    .map_err(|_| invalid())?;
    Ok(())
}

/// Fail before `git worktree add` when another worktree has `req.branch` checked out,
/// naming that worktree and what to run instead
fn refuse_branch_in_use(
    req: &CreateWorktreeRequest<'_>,
    porcelain: &str,
    list: &WorktreeList,
) -> Result<()> {
    let Some(entry) = list
        .entries()
        .iter()
        .find(|entry| entry.branch.as_deref() == Some(req.branch))
    else {
        return Ok(());
    };
    let path = Path::new(&entry.path);
    if !path.exists() {
        let canonical = canonicalize_allow_missing(path);
        let locked = locked_paths(porcelain)
            .iter()
            .any(|locked| canonicalize_allow_missing(Path::new(locked)) == canonical);
        let fix = if locked {
            format!(
                "git worktree unlock {}, then git worktree prune",
                entry.path
            )
        } else {
            "git worktree prune".to_string()
        };
        anyhow::bail!(
            "Branch {} is checked out in a missing worktree at {}. Run: {fix}",
            req.branch,
            entry.path
        );
    }
    let root = worktree_root_from_template(req.path_template, req.repo_root);
    anyhow::bail!(
        "Branch {} is already checked out in {}. Use: ofsht cd {}",
        req.branch,
        list.display_name(entry, root.as_deref()),
        list.cd_name(entry, root.as_deref())
    );
}

/// Fail before `git worktree add` when `path` is inside, contains, or is an existing worktree
/// other than the main one, whose directory still exists
///
/// Git refuses the containing and same-path cases only with "already exists", which does not
/// say that the directory is a worktree.
fn refuse_nesting(req: &CreateWorktreeRequest<'_>, path: &Path, list: &WorktreeList) -> Result<()> {
    let clash = list
        .non_main()
        .iter()
        .filter(|entry| Path::new(&entry.path).exists())
        .find_map(|entry| nesting(path, Path::new(&entry.path)).map(|kind| (kind, entry)));
    let Some((kind, entry)) = clash else {
        return Ok(());
    };
    let relation = match kind {
        Nesting::Inside => "is inside",
        Nesting::Contains => "contains",
        Nesting::Same => "is already",
    };
    let root = worktree_root_from_template(req.path_template, req.repo_root);
    anyhow::bail!(
        "Cannot create {}: it {relation} the worktree {}",
        display_path(&canonicalize_allow_missing(path)),
        list.display_name(entry, root.as_deref())
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrations::git::tests::MockGitClient;
    use std::cell::Cell;
    use std::path::PathBuf;

    struct MockZoxideClient {
        should_fail: bool,
    }

    impl MockZoxideClient {
        fn new() -> Self {
            Self { should_fail: false }
        }

        fn with_failure() -> Self {
            Self { should_fail: true }
        }
    }

    impl ZoxideClient for MockZoxideClient {
        fn add(&self, _path: &Path) -> Result<()> {
            if self.should_fail {
                anyhow::bail!("Mock zoxide failure");
            }
            Ok(())
        }
    }

    fn make_req<'a>(
        branch: &'a str,
        repo_root: &'a Path,
        path_template: &'a str,
        zoxide_enabled: bool,
    ) -> CreateWorktreeRequest<'a> {
        CreateWorktreeRequest {
            branch,
            start_point: None,
            repo_root,
            current_worktree: None,
            path_template,
            zoxide_enabled,
            detach: false,
        }
    }

    #[test]
    fn test_create_success() {
        let service = WorktreeService::new(MockGitClient::default(), MockZoxideClient::new());
        let repo_root = PathBuf::from("/test/repo");
        let req = make_req("feature", &repo_root, "../{repo}-worktrees/{branch}", true);

        let result = service.create(&req, (), |_, ()| Ok(()));

        assert!(result.is_ok());
        assert_eq!(
            result.unwrap(),
            PathBuf::from("/test/repo/../repo-worktrees/feature")
        );
    }

    #[test]
    fn test_create_with_start_point() {
        let service = WorktreeService::new(MockGitClient::default(), MockZoxideClient::new());
        let repo_root = PathBuf::from("/test/repo");
        let req = CreateWorktreeRequest {
            branch: "feature",
            start_point: Some("main"),
            repo_root: &repo_root,
            current_worktree: None,
            path_template: "../{repo}-worktrees/{branch}",
            zoxide_enabled: false,
            detach: false,
        };

        let result = service.create(&req, (), |_, ()| Ok(()));

        assert!(result.is_ok());
    }

    #[test]
    fn test_create_git_failure_skips_callback_and_zoxide() {
        let service = WorktreeService::new(
            MockGitClient {
                create_should_fail: true,
                ..Default::default()
            },
            MockZoxideClient::with_failure(),
        );
        let callback_called = Cell::new(false);
        let repo_root = PathBuf::from("/test/repo");
        let req = make_req("feature", &repo_root, "../{repo}-worktrees/{branch}", true);

        let result = service.create(&req, (), |_, ()| {
            callback_called.set(true);
            Ok(())
        });

        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Mock git create worktree failure"));
        assert!(
            !callback_called.get(),
            "callback must not run when git fails"
        );
    }

    #[test]
    fn test_create_callback_error_propagates_and_skips_zoxide() {
        let service = WorktreeService::new(
            MockGitClient::default(),
            MockZoxideClient::with_failure(), // would fail if reached
        );
        let repo_root = PathBuf::from("/test/repo");
        let req = make_req("feature", &repo_root, "../{repo}-worktrees/{branch}", true);

        let result = service.create(&req, (), |_, ()| anyhow::bail!("callback boom"));

        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("callback boom"));
    }

    #[test]
    fn test_create_zoxide_failure() {
        let service =
            WorktreeService::new(MockGitClient::default(), MockZoxideClient::with_failure());
        let repo_root = PathBuf::from("/test/repo");
        let req = make_req("feature", &repo_root, "../{repo}-worktrees/{branch}", true);

        let result = service.create(&req, (), |_, ()| Ok(()));

        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Mock zoxide failure"));
    }

    #[test]
    fn test_create_zoxide_disabled_skips_zoxide() {
        let service = WorktreeService::new(
            MockGitClient::default(),
            MockZoxideClient::with_failure(), // would fail if reached
        );
        let repo_root = PathBuf::from("/test/repo");
        let req = make_req("feature", &repo_root, "../{repo}-worktrees/{branch}", true);
        let req = CreateWorktreeRequest {
            zoxide_enabled: false,
            ..req
        };

        let result = service.create(&req, (), |_, ()| Ok(()));

        assert!(result.is_ok());
    }

    #[test]
    fn test_create_expands_relative_template() {
        let service = WorktreeService::new(MockGitClient::default(), MockZoxideClient::new());
        let repo_root = PathBuf::from("/Users/me/projects/myrepo");
        let req = make_req(
            "feat/auth",
            &repo_root,
            "../{repo}-worktrees/{branch}",
            false,
        );

        let result = service.create(&req, (), |_, ()| Ok(())).unwrap();

        assert_eq!(
            result,
            PathBuf::from("/Users/me/projects/myrepo/../myrepo-worktrees/feat/auth")
        );
    }

    #[test]
    fn test_create_expands_absolute_template() {
        let service = WorktreeService::new(MockGitClient::default(), MockZoxideClient::new());
        let repo_root = PathBuf::from("/Users/me/projects/myrepo");
        let req = make_req("feature", &repo_root, "/tmp/wt/{repo}/{branch}", false);

        let result = service.create(&req, (), |_, ()| Ok(())).unwrap();

        assert_eq!(result, PathBuf::from("/tmp/wt/myrepo/feature"));
    }
}
