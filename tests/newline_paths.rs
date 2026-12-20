#![allow(deprecated)]

use assert_cmd::prelude::*;
use assert_fs::TempDir;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Repository `app` with worktrees whose paths contain a newline
struct Fixture {
    _temp: TempDir,
    home: PathBuf,
    repo: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let temp = TempDir::new().unwrap();
        let home = temp.path().canonicalize().unwrap();
        let repo = home.join("app");
        std::fs::create_dir_all(&repo).unwrap();
        let fixture = Self {
            _temp: temp,
            home,
            repo,
        };
        fixture.git(&["init", "-b", "main"]);
        fixture.git(&["config", "user.name", "Test User"]);
        fixture.git(&["config", "user.email", "test@example.com"]);
        fixture.git(&["commit", "--allow-empty", "-m", "Initial commit"]);
        fixture
    }

    fn git(&self, args: &[&str]) {
        let mut command = Command::new("git");
        self.isolate(&mut command);
        let output = command.args(args).output().unwrap();
        assert!(
            output.status.success(),
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn isolate(&self, command: &mut Command) {
        command
            .current_dir(&self.repo)
            .env("HOME", &self.home)
            .env("XDG_CONFIG_HOME", self.home.join(".config"));
    }

    fn ofsht(&self, args: &[&str]) -> Output {
        let mut command = Command::cargo_bin("ofsht").unwrap();
        self.isolate(&mut command);
        command.args(args).output().unwrap()
    }

    fn newline_path(&self) -> PathBuf {
        self.home.join("w/nl\nx")
    }

    fn add_newline_worktree(&self) {
        let path = self.newline_path();
        self.git(&["worktree", "add", "-b", "nlx", path.to_str().unwrap()]);
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn cd_prints_the_whole_path() {
    let fixture = Fixture::new();
    fixture.add_newline_worktree();

    let output = fixture.ofsht(&["cd", "nlx"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        stdout(&output).trim_end_matches('\n'),
        fixture.newline_path().to_str().unwrap()
    );
}

#[test]
fn ls_does_not_report_the_worktree_missing() {
    let fixture = Fixture::new();
    fixture.add_newline_worktree();

    let output = fixture.ofsht(&["ls", "--status"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(!stdout(&output).contains("missing"), "{}", stdout(&output));
}

#[test]
fn rm_removes_the_worktree() {
    let fixture = Fixture::new();
    fixture.add_newline_worktree();

    let output = fixture.ofsht(&["rm", "nlx"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(!Path::new(&fixture.newline_path()).exists());
}

#[test]
fn add_names_the_whole_path_of_a_worktree_holding_the_branch() {
    let fixture = Fixture::new();
    fixture.add_newline_worktree();

    let output = fixture.ofsht(&["add", "nlx"]);

    assert!(!output.status.success());
    let message = stderr(&output);
    assert!(
        message.contains("already checked out") && !message.contains("missing"),
        "{message}"
    );
}

#[test]
fn add_reports_a_missing_locked_worktree_with_its_whole_path() {
    let fixture = Fixture::new();
    fixture.add_newline_worktree();
    let path = fixture.newline_path();
    fixture.git(&["worktree", "lock", path.to_str().unwrap()]);
    std::fs::remove_dir_all(&path).unwrap();

    let output = fixture.ofsht(&["add", "nlx"]);

    assert!(!output.status.success());
    let message = stderr(&output);
    assert!(
        message.contains(&format!("git worktree unlock {}", path.display())),
        "{message}"
    );
}
