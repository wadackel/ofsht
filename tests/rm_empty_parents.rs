#![allow(deprecated)]

use assert_cmd::prelude::*;
use assert_fs::TempDir;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn git(dir: &Path, args: &[&str]) {
    let output = Command::new("git")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// A `main` repository at `<temp>/app`, run with HOME and git's global/system config isolated
struct Fixture {
    temp: TempDir,
    repo: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let temp = TempDir::new().unwrap();
        let repo = temp.path().join("app");
        std::fs::create_dir_all(&repo).unwrap();
        git(&repo, &["init", "-q", "-b", "main"]);
        git(&repo, &["config", "user.name", "Test User"]);
        git(&repo, &["config", "user.email", "test@example.com"]);
        git(&repo, &["config", "core.excludesFile", "/dev/null"]);
        std::fs::write(repo.join(".git/info/exclude"), ".ofsht.toml\n").unwrap();
        git(
            &repo,
            &["commit", "-q", "--allow-empty", "-m", "Initial commit"],
        );
        Self { temp, repo }
    }

    fn ofsht_in(&self, dir: &Path, args: &[&str]) -> Output {
        let home = self.temp.path().join("home");
        Command::cargo_bin("ofsht")
            .unwrap()
            .current_dir(dir)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("HOME", &home)
            .env("XDG_CONFIG_HOME", home.join(".config"))
            .env("_ZO_DATA_DIR", home.join("zoxide"))
            .args(args)
            .output()
            .unwrap()
    }

    fn ofsht(&self, args: &[&str]) -> Output {
        let output = self.ofsht_in(&self.repo, args);
        assert!(
            output.status.success(),
            "ofsht {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        output
    }

    fn root(&self) -> PathBuf {
        self.temp.path().join("app-worktrees")
    }
}

#[test]
fn rm_removes_empty_parents_up_to_but_not_including_the_root() {
    let fixture = Fixture::new();
    fixture.ofsht(&["create", "feat/a/b"]);
    assert!(fixture.root().join("feat/a/b").is_dir());

    fixture.ofsht(&["rm", "feat/a/b"]);

    assert!(!fixture.root().join("feat").exists());
    assert!(fixture.root().is_dir(), "the worktree root itself stays");
}

#[test]
fn rm_stops_at_the_first_parent_that_is_not_empty() {
    let fixture = Fixture::new();
    fixture.ofsht(&["create", "feat/x"]);
    fixture.ofsht(&["create", "feat/y"]);
    fixture.ofsht(&["create", "deep/q/r"]);
    std::fs::write(fixture.root().join("deep/keep.txt"), "keep").unwrap();

    fixture.ofsht(&["rm", "feat/x", "deep/q/r"]);

    assert!(fixture.root().join("feat/y").is_dir());
    assert!(!fixture.root().join("deep/q").exists());
    assert_eq!(
        std::fs::read_to_string(fixture.root().join("deep/keep.txt")).unwrap(),
        "keep"
    );
}

#[test]
fn rm_of_the_current_worktree_removes_its_empty_parents() {
    let fixture = Fixture::new();
    fixture.ofsht(&["create", "feat/a/b"]);
    let worktree = fixture.root().join("feat/a/b");

    let output = fixture.ofsht_in(&worktree, &["rm", "."]);

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!fixture.root().join("feat").exists());
    assert!(fixture.root().is_dir());
}

#[test]
fn dry_run_leaves_parent_directories() {
    let fixture = Fixture::new();
    fixture.ofsht(&["create", "feat/a/b"]);

    fixture.ofsht(&["rm", "--dry-run", "feat/a/b"]);

    assert!(fixture.root().join("feat/a/b").is_dir());
}

#[test]
fn rm_leaves_the_parents_of_a_worktree_outside_the_root() {
    let fixture = Fixture::new();
    let outside = fixture.temp.path().join("outside/nest");
    std::fs::create_dir_all(&outside).unwrap();
    let worktree = outside.join("wt");
    git(
        &fixture.repo,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "side",
            worktree.to_str().unwrap(),
        ],
    );

    fixture.ofsht(&["rm", worktree.to_str().unwrap()]);

    assert!(!worktree.exists());
    assert!(outside.is_dir());
}

#[test]
fn rm_leaves_parents_when_the_template_has_no_branch() {
    let fixture = Fixture::new();
    std::fs::write(
        fixture.repo.join(".ofsht.toml"),
        "[worktree]\ndir = \"../fixed\"\n",
    )
    .unwrap();
    let parent = fixture.temp.path().join("fixed/a");
    std::fs::create_dir_all(&parent).unwrap();
    let worktree = parent.join("wt");
    git(
        &fixture.repo,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "nob",
            worktree.to_str().unwrap(),
        ],
    );

    fixture.ofsht(&["rm", worktree.to_str().unwrap()]);

    assert!(!worktree.exists());
    assert!(parent.is_dir());
}

#[test]
fn rm_of_a_missing_worktree_removes_the_empty_parents_that_remain() {
    let fixture = Fixture::new();
    fixture.ofsht(&["create", "feat/a/b"]);
    std::fs::remove_dir_all(fixture.root().join("feat/a")).unwrap();

    fixture.ofsht(&["rm", "feat/a/b"]);

    assert!(!fixture.root().join("feat").exists());
    assert!(fixture.root().is_dir());
}
