use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[test]
fn test_dynamic_completion_with_complete_env() {
    let output = Command::new("cargo")
        .args(["run", "--"])
        .env("COMPLETE", "bash")
        .output()
        .expect("Failed to execute command");

    // When COMPLETE env is set, the program should handle completion and exit successfully
    assert!(
        output.status.success(),
        "Command should succeed with COMPLETE=bash"
    );
}

#[test]
fn test_completions_bash() {
    let output = Command::new("cargo")
        .args(["run", "--", "completion", "bash"])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success(), "Command should succeed");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty(), "Output should not be empty");
    // Should contain dynamic completion setup instructions
    assert!(
        stdout.contains("source") || stdout.contains("COMPLETE"),
        "Should contain setup instructions for dynamic completion"
    );
}

#[test]
fn test_completions_zsh() {
    let output = Command::new("cargo")
        .args(["run", "--", "completion", "zsh"])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success(), "Command should succeed");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty(), "Output should not be empty");
    assert!(
        stdout.contains("source") || stdout.contains("COMPLETE"),
        "Should contain setup instructions for dynamic completion"
    );
}

#[test]
fn test_completions_fish() {
    let output = Command::new("cargo")
        .args(["run", "--", "completion", "fish"])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success(), "Command should succeed");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty(), "Output should not be empty");
    assert!(
        stdout.contains("source") || stdout.contains("COMPLETE"),
        "Should contain setup instructions for dynamic completion"
    );
}

#[test]
fn test_completions_invalid_shell() {
    let output = Command::new("cargo")
        .args(["run", "--", "completion", "invalid"])
        .output()
        .expect("Failed to execute command");

    assert!(
        !output.status.success(),
        "Command should fail for invalid shell"
    );
}

// ----- Flag-filter integration tests -----
// These tests exercise the FilteredBash/Zsh/Fish adapters end-to-end by invoking
// the binary directly via CARGO_BIN_EXE_ofsht (no cargo run recompilation).

/// What `cd <TAB>` offers in a `CompletionRepo`: the main worktree and its two linked ones.
const CD_CANDIDATES: [&str; 3] = ["@", "fix/x-v-y", "topic-h"];

/// A throwaway repository whose linked worktrees are the only ones completion can see.
/// Two branch names contain `-v` and `-h` so a host checkout with such branches cannot be
/// mistaken for a flag leak, and exact candidate lists catch any host worktree that leaks in.
struct CompletionRepo {
    _temp: tempfile::TempDir,
    repo: PathBuf,
    home: PathBuf,
}

impl CompletionRepo {
    const BRANCHES: [&'static str; 2] = ["fix/x-v-y", "topic-h"];

    fn new() -> Self {
        let temp = tempfile::TempDir::new().expect("failed to create temp dir");
        let root = temp.path().canonicalize().expect("failed to canonicalize");
        let repo = root.join("repo");
        let home = root.join("home");
        fs::create_dir_all(&repo).unwrap();
        fs::create_dir_all(&home).unwrap();
        let me = Self {
            _temp: temp,
            repo,
            home,
        };
        me.git(&["init", "-b", "main"]);
        me.git(&["config", "user.name", "Test User"]);
        me.git(&["config", "user.email", "test@example.com"]);
        me.git(&["commit", "--allow-empty", "-m", "Initial commit"]);
        for branch in Self::BRANCHES {
            let path = root.join("repo-worktrees").join(branch);
            me.git(&[
                "worktree",
                "add",
                "-b",
                branch,
                path.to_str().expect("utf-8 path"),
            ]);
        }
        me
    }

    fn git(&self, args: &[&str]) {
        let output = Command::new("git")
            .args(args)
            .current_dir(&self.repo)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .expect("failed to run git");
        assert!(
            output.status.success(),
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn complete(&self, shell: &str, index: Option<usize>, words: &[&str]) -> String {
        let bin = env!("CARGO_BIN_EXE_ofsht");
        let mut cmd = Command::new(bin);
        cmd.current_dir(&self.repo)
            .env("HOME", &self.home)
            .env("XDG_CONFIG_HOME", self.home.join(".config"))
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("COMPLETE", shell)
            .env("_CLAP_IFS", "\n");
        if let Some(i) = index {
            cmd.env("_CLAP_COMPLETE_INDEX", i.to_string());
        }
        cmd.arg("--");
        cmd.args(words);
        let output = cmd
            .output()
            .unwrap_or_else(|e| panic!("failed to invoke {bin}: {e}"));
        assert!(
            output.status.success(),
            "binary exited non-zero: stderr={}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).into_owned()
    }
}

fn lines(stdout: &str) -> Vec<&str> {
    stdout.lines().collect()
}

#[test]
fn test_cd_empty_word_excludes_flags() {
    let repo = CompletionRepo::new();
    let stdout = repo.complete("bash", Some(2), &["ofsht", "cd", ""]);
    let mut got = lines(&stdout);
    got.sort_unstable();
    assert_eq!(got, CD_CANDIDATES, "stdout: {stdout:?}");
}

#[test]
fn test_cd_dash_includes_flags() {
    let repo = CompletionRepo::new();
    let stdout = repo.complete("bash", Some(2), &["ofsht", "cd", "-"]);
    assert!(
        stdout.contains("--color"),
        "--color must appear when dash typed: {stdout:?}"
    );
}

#[test]
fn test_toplevel_empty_word_excludes_flags() {
    let repo = CompletionRepo::new();
    let stdout = repo.complete("bash", Some(1), &["ofsht", ""]);
    let got = lines(&stdout);
    for expected in ["add", "cd", "rm", "switch"] {
        assert!(
            got.contains(&expected),
            "{expected} must appear in top-level completion: {stdout:?}"
        );
    }
    for line in &got {
        assert!(
            !line.starts_with('-'),
            "flag {line:?} must not appear in top-level completion with empty current word: {stdout:?}"
        );
    }
}

#[test]
fn switch_selector_completion_excludes_main() {
    let repo = CompletionRepo::new();
    let flags = repo.complete("bash", Some(2), &["ofsht", "switch", "--"]);
    assert!(lines(&flags).contains(&"--in"), "{flags}");
    let main = repo.complete("bash", Some(3), &["ofsht", "switch", "--in", "@"]);
    assert!(!lines(&main).contains(&"@"), "{main}");
}

#[test]
fn test_option_value_completion_intact() {
    let repo = CompletionRepo::new();
    let stdout = repo.complete("bash", Some(2), &["ofsht", "--color", ""]);
    let mut got = lines(&stdout);
    got.sort_unstable();
    assert_eq!(got, ["always", "auto", "never"], "stdout: {stdout:?}");
}

#[test]
fn test_zsh_empty_word_excludes_flags() {
    let repo = CompletionRepo::new();
    let stdout = repo.complete("zsh", Some(2), &["ofsht", "cd", ""]);
    let mut got = lines(&stdout);
    got.sort_unstable();
    assert_eq!(got, CD_CANDIDATES, "stdout: {stdout:?}");
}

#[test]
fn test_fish_empty_word_excludes_flags() {
    // Fish uses args.len() - 1 as index; _CLAP_COMPLETE_INDEX is ignored.
    let repo = CompletionRepo::new();
    let stdout = repo.complete("fish", None, &["ofsht", "cd", ""]);
    let mut got = lines(&stdout);
    got.sort_unstable();
    assert_eq!(got, CD_CANDIDATES, "stdout: {stdout:?}");
}
