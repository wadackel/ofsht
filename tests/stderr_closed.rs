#![allow(deprecated)]
use assert_cmd::prelude::*;
use assert_fs::TempDir;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Fixture {
    temp: TempDir,
    repo: PathBuf,
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

impl Fixture {
    fn new() -> Self {
        let temp = TempDir::new().unwrap();
        let repo = temp.path().join("app");
        std::fs::create_dir_all(&repo).unwrap();
        git(&repo, &["init", "-qb", "main"]);
        std::fs::write(repo.join("README.md"), "a").unwrap();
        std::fs::write(repo.join(".env"), "secret").unwrap();
        std::fs::write(repo.join(".gitignore"), ".env\n").unwrap();
        std::fs::write(
            repo.join(".ofsht.toml"),
            "[worktree]\ndir='../pool/{branch}'\n[hooks.create]\ncopy=['.env']\nrun=['echo hook output; touch ../done-$(basename $PWD)']\n",
        )
        .unwrap();
        git(&repo, &["add", "README.md", ".gitignore"]);
        git(&repo, &["commit", "-qm", "initial"]);
        let config = temp.path().join("config/ofsht");
        std::fs::create_dir_all(&config).unwrap();
        std::fs::write(
            config.join("config.toml"),
            "[integration.zoxide]\nenabled = false\n",
        )
        .unwrap();
        let fixture = Self { temp, repo };
        fixture.command(&["add", "slot-1"]).assert().success();
        fixture
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::cargo_bin("ofsht").unwrap();
        command
            .args(args)
            .current_dir(&self.repo)
            .env("XDG_CONFIG_HOME", self.temp.path().join("config"))
            .env("NO_COLOR", "1");
        command
    }

    // The read end is dropped, so every write to stderr fails with a broken pipe.
    fn run_with_closed_stderr(&self, args: &[&str]) -> Output {
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        self.command(args).stderr(writer).output().unwrap()
    }
}

#[test]
fn sync_does_its_work_and_exits_zero_when_stderr_is_closed() {
    let fixture = Fixture::new();
    let copied = fixture.temp.path().join("pool/slot-1/.env");
    std::fs::remove_file(&copied).unwrap();

    let output = fixture.run_with_closed_stderr(&["sync"]);

    assert_eq!(output.status.code(), Some(0));
    assert!(copied.exists(), "sync must still apply the hooks");
}

#[test]
fn verbose_hook_output_does_not_stop_the_hook_when_stderr_is_closed() {
    let fixture = Fixture::new();
    let marker = fixture.temp.path().join("pool/done-slot-1");
    std::fs::remove_file(&marker).unwrap();

    let output = fixture.run_with_closed_stderr(&["sync", "--verbose"]);

    assert_eq!(output.status.code(), Some(0));
    assert!(marker.exists(), "the hook must run to its end");
}

#[test]
fn add_creates_the_worktree_and_exits_zero_when_stderr_is_closed() {
    let fixture = Fixture::new();

    let output = fixture.run_with_closed_stderr(&["add", "zzz"]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        fixture
            .temp
            .path()
            .canonicalize()
            .unwrap()
            .join("pool/zzz")
            .to_str()
            .unwrap()
    );
    assert!(fixture.temp.path().join("pool/zzz/.env").exists());
    assert!(fixture.temp.path().join("pool/done-zzz").exists());
}

#[test]
fn rm_removes_the_worktree_and_exits_zero_when_stderr_is_closed() {
    let fixture = Fixture::new();

    let output = fixture.run_with_closed_stderr(&["rm", "slot-1"]);

    assert_eq!(output.status.code(), Some(0));
    assert!(!fixture.temp.path().join("pool/slot-1").exists());
}

#[test]
fn error_exit_code_is_kept_when_stderr_is_closed() {
    let fixture = Fixture::new();

    let output = fixture.run_with_closed_stderr(&["rm", "missing"]);

    assert_eq!(output.status.code(), Some(1));
}
