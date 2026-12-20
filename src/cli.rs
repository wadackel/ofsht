use clap::{Parser, Subcommand};
use clap_complete::engine::{ArgValueCompleter, CompletionCandidate};
use std::ffi::OsStr;

use crate::integrations::git::{GitClient, RealGitClient};

/// Git worktree management tool
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Cli {
    /// When to use colored output
    #[arg(long, value_name = "WHEN", global = true, ignore_case = true)]
    pub color: Option<crate::color::ColorMode>,

    /// Show verbose output (e.g., full hook command output)
    #[arg(long, short = 'v', global = true)]
    pub verbose: bool,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Create a new worktree with a branch
    Add {
        /// Branch name for the new worktree (read from stdin when omitted and stdin is piped)
        #[arg(add = ArgValueCompleter::new(list_git_branches))]
        branch: Option<String>,
        /// Start point (branch, tag, or commit) for the new branch.
        /// Defaults to the HEAD of the worktree the command runs in.
        #[arg(add = ArgValueCompleter::new(list_git_refs))]
        start_point: Option<String>,
        /// Create a new tmux window for the worktree
        #[arg(long, conflicts_with = "no_tmux")]
        tmux: bool,
        /// Skip tmux window creation (overrides config behavior)
        #[arg(long, conflicts_with = "tmux")]
        no_tmux: bool,
        /// Create the worktree on a detached HEAD without creating a branch; the name only
        /// sets the worktree's directory
        #[arg(long)]
        detach: bool,
    },
    /// Open a branch in an existing worktree, reusing a selected clean member when needed
    Switch {
        /// Branch or #issue/PR reference (read from stdin when omitted)
        #[arg(add = ArgValueCompleter::new(list_git_branches))]
        branch: Option<String>,
        /// Linked worktree to reuse when the branch has no existing checkout
        #[arg(long = "in", value_name = "WORKTREE", add = ArgValueCompleter::new(list_linked_worktrees))]
        worktree: Option<String>,
    },
    /// Create a new worktree without navigation
    Create {
        /// Branch name for the new worktree (read from stdin when omitted and stdin is piped)
        #[arg(add = ArgValueCompleter::new(list_git_branches))]
        branch: Option<String>,
        /// Start point (branch, tag, or commit) for the new branch.
        /// Defaults to the HEAD of the worktree the command runs in.
        #[arg(add = ArgValueCompleter::new(list_git_refs))]
        start_point: Option<String>,
        /// Create the worktree on a detached HEAD without creating a branch; the name only
        /// sets the worktree's directory
        #[arg(long)]
        detach: bool,
    },
    /// List all worktrees
    Ls {
        /// Show worktree paths
        #[arg(long)]
        show_path: bool,
        /// Include working-tree changes and ahead/behind counts from local upstream refs
        #[arg(long)]
        status: bool,
        /// Print a JSON array with worktree identity and state
        #[arg(long, conflicts_with = "show_path")]
        json: bool,
    },
    /// Remove a worktree
    /// When no targets are provided, fzf will be used for interactive multi-selection (if enabled)
    Rm {
        /// Worktree name(s) to remove (optional with fzf)
        #[arg(num_args = 0.., value_name = "TARGET", add = ArgValueCompleter::new(list_linked_worktrees))]
        targets: Vec<String>,
        /// Keep the worktree's branches instead of deleting them
        #[arg(long, conflicts_with = "force_branch")]
        keep_branch: bool,
        /// Delete the worktree's branch even if it is not fully merged (`git branch -D`);
        /// default branches are always kept
        #[arg(long, conflicts_with = "keep_branch")]
        force_branch: bool,
        /// Remove worktrees with modified or untracked files, initialized submodules, commits
        /// only a detached HEAD reaches, or an operation in progress; locked worktrees are
        /// still refused
        #[arg(long)]
        force: bool,
        /// Print what would be removed, which hooks would run, and what would happen to each
        /// branch, without changing anything; exits 1 when any target would be refused
        #[arg(long)]
        dry_run: bool,
    },
    /// Navigate to a worktree (prints path)
    /// When name is not provided, fzf will be used for interactive selection (if enabled)
    Cd {
        /// Worktree name to navigate to (optional with fzf)
        #[arg(add = ArgValueCompleter::new(list_git_worktrees))]
        name: Option<String>,
    },
    /// Initialize configuration files (creates both global and local configs by default)
    Init {
        /// Generate only global config
        #[arg(long, conflicts_with = "local")]
        global: bool,
        /// Generate only local config
        #[arg(long, conflicts_with = "global")]
        local: bool,
        /// Overwrite existing config files
        #[arg(short, long)]
        force: bool,
    },
    /// Generate shell completion script
    Completion {
        /// Shell type (bash, zsh, fish)
        shell: String,
    },
    /// Generate shell integration script
    ShellInit {
        /// Shell type (bash, zsh, fish)
        shell: String,
    },
    /// Open all worktrees in tmux windows or panes
    Open {
        /// Open each worktree in a separate pane (in the current window)
        #[arg(long, conflicts_with = "window")]
        pane: bool,
        /// Open each worktree in a separate tmux window
        #[arg(long, conflicts_with = "pane")]
        window: bool,
    },
    /// Sync hook file operations to existing worktrees
    ///
    /// Re-applies hooks.create (run/copy/link) to selected non-main worktrees, or all by default.
    /// When no flags are specified, all actions are executed.
    Sync {
        /// Worktree targets: branch, name, path, or . for the current worktree
        #[arg(num_args = 0.., value_name = "TARGET", add = ArgValueCompleter::new(list_linked_worktrees))]
        targets: Vec<String>,
        /// Replace differing copied files, discarding their local changes
        #[arg(long)]
        overwrite: bool,
        /// Only execute run commands
        #[arg(long)]
        run: bool,
        /// Only execute copy operations
        #[arg(long)]
        copy: bool,
        /// Only execute link operations
        #[arg(long)]
        link: bool,
    },
}

/// List Git refs (branches and tags) for completion of start-point arguments
///
/// Returns empty Vec if git command fails (e.g., not in a git repository)
/// Includes local branches, remote branches, and tags
/// Filters refs by the provided prefix
/// Excludes symbolic refs like origin/HEAD
#[must_use]
pub fn list_git_refs(current: &OsStr) -> Vec<CompletionCandidate> {
    let git = RealGitClient;
    let Ok(stdout) = git.for_each_ref(
        &["refs/heads", "refs/remotes", "refs/tags"],
        "%(refname:short)%09%(symref)",
        None,
    ) else {
        return Vec::new();
    };

    let prefix = current.to_string_lossy();

    stdout
        .lines()
        .filter_map(|line| {
            let parts: Vec<&str> = line.split('\t').collect();
            let refname = parts.first()?.trim();
            let symref = parts.get(1).map_or("", |s| s.trim());

            // Filter out symbolic refs (symref column is non-empty)
            if !symref.is_empty() {
                return None;
            }

            // Filter by prefix
            if !refname.starts_with(&*prefix) {
                return None;
            }

            Some(CompletionCandidate::new(refname))
        })
        .collect()
}

/// List local Git branches for completion of a new worktree's branch name
///
/// Returns empty Vec if git command fails (e.g., not in a git repository)
/// Filters branches by the provided prefix
#[must_use]
pub fn list_git_branches(current: &OsStr) -> Vec<CompletionCandidate> {
    let git = RealGitClient;
    // Local branches only: `add` refuses a remote-tracking name, which the start point takes
    let Ok(stdout) = git.for_each_ref(&["refs/heads"], "%(refname:lstrip=2)", None) else {
        return Vec::new();
    };

    let prefix = current.to_string_lossy();

    stdout
        .lines()
        .map(str::trim)
        .filter(|refname| refname.starts_with(&*prefix))
        .map(CompletionCandidate::new)
        .collect()
}

/// List the linked worktrees for completion, without the main worktree's `@`
///
/// For commands that always refuse the main worktree (`rm`, `sync`, `switch --in`).
#[must_use]
pub fn list_linked_worktrees(current: &OsStr) -> Vec<CompletionCandidate> {
    worktree_candidates(current, false)
}

/// List Git worktrees for completion
///
/// Returns empty Vec if git command fails
/// Filters worktree branch names by the provided prefix
/// Includes "@" as the main worktree
#[must_use]
pub fn list_git_worktrees(current: &OsStr) -> Vec<CompletionCandidate> {
    worktree_candidates(current, true)
}

fn worktree_candidates(current: &OsStr, include_main: bool) -> Vec<CompletionCandidate> {
    let git = RealGitClient;
    let Ok(stdout) = git.list_worktrees(None) else {
        return Vec::new();
    };

    let list = crate::domain::worktree::WorktreeList::parse(&stdout, None);

    // An unreadable config falls back to the defaults, as `cd` does, so both agree on the root
    let root = crate::commands::common::get_main_repo_root()
        .ok()
        .and_then(|repo_root| {
            let config = crate::config::Config::load_from_repo_root(&repo_root).unwrap_or_default();
            crate::domain::worktree::worktree_root_from_template(&config.worktree.dir, &repo_root)
        });

    ordered_worktree_names(
        &list,
        root.as_deref(),
        include_main,
        &current.to_string_lossy(),
    )
    .into_iter()
    .map(CompletionCandidate::new)
    .collect()
}

/// Names that reach a worktree, in the order `ofsht ls` lists the worktrees
///
/// The shell registers the completer with `-o nosort`, so this order is what the user sees.
fn ordered_worktree_names(
    list: &crate::domain::worktree::WorktreeList,
    root: Option<&std::path::Path>,
    include_main: bool,
    prefix: &str,
) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    let mut push = |name: String| {
        if name.starts_with(prefix) && !names.contains(&name) {
            names.push(name);
        }
    };

    if include_main {
        push("@".to_string());
    }

    // Offer a branch name or short name only when typing it reaches the same worktree
    for entry in list.non_main() {
        if let Some(branch) = &entry.branch {
            if list.reaches(branch, entry, root) {
                push(branch.clone());
            }
        }
        if let Some(name) = list.short_name(entry, root) {
            push(name);
        }
    }

    names
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::worktree::WorktreeList;
    use std::collections::HashSet;

    #[test]
    fn verify_cli() {
        use clap::CommandFactory;
        Cli::command().debug_assert();
    }

    #[test]
    fn test_list_git_branches_matches_local_branches() {
        // CI checks out a detached HEAD with no local branch, so compare with git rather
        // than expecting at least one
        let expected: HashSet<String> = RealGitClient
            .for_each_ref(&["refs/heads"], "%(refname:lstrip=2)", None)
            .unwrap_or_default()
            .lines()
            .map(str::to_string)
            .collect();
        let result: HashSet<String> = list_git_branches(OsStr::new(""))
            .iter()
            .map(|candidate| candidate.get_value().to_string_lossy().to_string())
            .collect();
        assert_eq!(result, expected);
    }

    #[test]
    fn test_list_git_branches_returns_completion_candidates() {
        // Verify that the returned values are valid CompletionCandidates
        let result = list_git_branches(OsStr::new(""));
        for candidate in result {
            // Each candidate should have non-empty value
            assert!(
                !candidate.get_value().is_empty(),
                "Branch name should not be empty"
            );
        }
    }

    #[test]
    fn test_list_git_branches_filters_by_prefix() {
        // Test that branches are filtered by prefix

        // Get all branches first
        let all_branches = list_git_branches(OsStr::new(""));

        if let Some(first_branch) = all_branches.first() {
            let branch_str = first_branch.get_value().to_string_lossy();
            if branch_str.len() >= 2 {
                let prefix = &branch_str[..2]; // Take first 2 characters as prefix
                let filtered = list_git_branches(OsStr::new(prefix));

                // All filtered branches should start with the prefix
                for candidate in &filtered {
                    let value = candidate.get_value().to_string_lossy();
                    assert!(
                        value.starts_with(prefix),
                        "Branch '{value}' should start with prefix '{prefix}'"
                    );
                }

                // Filtered list should be <= all branches
                assert!(filtered.len() <= all_branches.len());
            }
        }
    }

    /// Helper: extract branch names from non-main worktrees, mirroring the
    /// completion path inside `list_git_worktrees`.
    fn worktree_list_branches(output: &str) -> Vec<String> {
        WorktreeList::parse(output, None)
            .non_main()
            .iter()
            .filter_map(|e| e.branch.clone())
            .collect()
    }

    #[test]
    fn test_worktree_list_branches_excludes_main() {
        let output = "worktree /path/to/main
branch refs/heads/main

worktree /path/to/feature
branch refs/heads/feature

";
        let result = worktree_list_branches(output);
        assert_eq!(result, vec!["feature"]);
    }

    #[test]
    fn test_worktree_list_branches_multiple_worktrees() {
        let output = "worktree /path/to/main
branch refs/heads/main

worktree /path/to/feature-a
branch refs/heads/feature-a

worktree /path/to/feature-b
branch refs/heads/feature-b

";
        let result = worktree_list_branches(output);
        assert_eq!(result, vec!["feature-a", "feature-b"]);
    }

    #[test]
    fn test_worktree_list_branches_empty() {
        let output = "";
        let result = worktree_list_branches(output);
        assert!(result.is_empty());
    }

    #[test]
    fn test_completion_excludes_main_branch_for_malformed_separator_missing() {
        // Regression for a latent bug in the previous standalone branch-list parser
        // (worktree-index threshold mismatch): when entry separators were missing
        // the main branch leaked into completion candidates. WorktreeList::parse uses
        // index-0-is-main semantics so the main branch must never appear here.
        let output = "worktree /path/to/main\nbranch refs/heads/main\nworktree /path/to/feat\nbranch refs/heads/feat\n";
        let result = worktree_list_branches(output);
        assert!(
            !result.contains(&"main".to_string()),
            "main branch must not be in completion candidates even with missing entry separators: {result:?}"
        );
        assert!(
            result.contains(&"feat".to_string()),
            "non-main branch must still be present: {result:?}"
        );
    }

    #[test]
    fn test_ordered_worktree_names_follow_list_order_with_main_first() {
        let output = "worktree /repo\nbranch refs/heads/main\n\n\
worktree /wt/slot-10\nbranch refs/heads/slot-10\n\n\
worktree /wt/slot-2\nbranch refs/heads/slot-2\n\n\
worktree /wt/slot-1\nbranch refs/heads/slot-1\n\n";
        let list = WorktreeList::parse(output, None);
        let root = std::path::Path::new("/wt");

        assert_eq!(
            ordered_worktree_names(&list, Some(root), true, ""),
            ["@", "slot-1", "slot-2", "slot-10"]
        );
        assert_eq!(
            ordered_worktree_names(&list, Some(root), false, "slot-1"),
            ["slot-1", "slot-10"]
        );
    }

    #[test]
    fn test_list_git_worktrees_includes_at_symbol() {
        // Test that @ is included in worktree completion candidates
        let result = list_git_worktrees(OsStr::new(""));
        // Should include @ as the first candidate (or at least include it)
        let has_at = result.iter().any(|c| c.get_value() == "@");
        assert!(has_at, "Completion candidates should include @");
    }

    #[test]
    fn test_list_git_worktrees_filters_at_symbol() {
        // Test that @ is filtered correctly by prefix
        let result = list_git_worktrees(OsStr::new("@"));
        // Should include @ when prefix is @
        let has_at = result.iter().any(|c| c.get_value() == "@");
        assert!(
            has_at,
            "Completion candidates should include @ when prefix is @"
        );
    }

    #[test]
    fn test_list_git_worktrees_excludes_at_with_different_prefix() {
        // Test that @ is excluded when prefix doesn't match
        let result = list_git_worktrees(OsStr::new("feature"));
        // Should not include @ when prefix is "feature"
        let has_at = result.iter().any(|c| c.get_value() == "@");
        assert!(
            !has_at,
            "Completion candidates should not include @ when prefix is 'feature'"
        );
    }
}
