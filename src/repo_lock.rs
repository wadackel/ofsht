//! Repository lock that serializes the commands whose checks guard a change

use anyhow::{Context, Result};
use std::ffi::{OsStr, OsString};
use std::fs::{File, TryLockError};
use std::path::Path;

use crate::output::stderrln;

/// File name of the lock, kept in the repository's common Git directory
pub const LOCK_FILE_NAME: &str = "ofsht.lock";

/// Environment variable naming the process that holds a lock and its common Git directory,
/// as `<pid>:<dir>`
pub const HELD_ENV: &str = "OFSHT_REPO_LOCK_HELD";

/// An exclusive advisory lock on `<common git dir>/ofsht.lock`, released when dropped
///
/// Git takes no lock between finding that no worktree has a branch and checking it out, so
/// two commands that check at the same time both pass. The operating system releases the
/// lock when its holder exits, so a crashed process leaves nothing to clean up, and the
/// file itself stays in place: deleting it would let a waiter lock a file nobody else opens.
///
/// While it is held, the processes this one starts (hooks, and Git with its own hooks) see
/// [`HELD_ENV`] and pass through the lock of the same repository without taking it.
#[must_use = "the lock is released when it is dropped"]
pub struct RepoLock {
    _file: Option<File>,
    on_drop: MarkerOnDrop,
}

/// What dropping a guard does to [`HELD_ENV`]: put back what was there before it set its own
enum MarkerOnDrop {
    Keep,
    Remove,
    Restore(OsString),
}

impl RepoLock {
    /// Take the lock of the repository whose common Git directory is `common_dir`, waiting
    /// while another process holds it
    ///
    /// A filesystem that cannot lock the file gets a warning and an unlocked guard.
    ///
    /// # Errors
    /// Returns an error when the lock file cannot be opened or waiting for it fails.
    pub fn acquire(common_dir: &Path) -> Result<Self> {
        let identity = common_dir
            .canonicalize()
            .unwrap_or_else(|_| common_dir.to_path_buf());
        let path = common_dir.join(LOCK_FILE_NAME);
        let file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)
            .with_context(|| format!("Failed to open lock file {}", path.display()))?;
        let failed = || format!("Failed to lock {}", path.display());
        match file.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => {
                // A hook started under the lock runs while its holder waits for it to exit,
                // so waiting would never end. A marker inherited by a process that outlived
                // its holder names a process that is gone, and that run waits like any other.
                if std::env::var_os(HELD_ENV)
                    .is_some_and(|held| held_by_live_process(&held, &identity))
                {
                    return Ok(Self {
                        _file: None,
                        on_drop: MarkerOnDrop::Keep,
                    });
                }
                stderrln!("Waiting for another ofsht command to finish in this repository");
                file.lock().with_context(failed)?;
            }
            // Some network and FUSE filesystems refuse flock; failing there would stop the
            // commands that take it outright, where they worked before the lock existed
            Err(TryLockError::Error(error)) => stderrln!(
                "Warning: {}: {error}; continuing without the lock",
                failed()
            ),
        }
        let on_drop =
            std::env::var_os(HELD_ENV).map_or(MarkerOnDrop::Remove, MarkerOnDrop::Restore);
        let mut marker = OsString::from(format!("{}:", std::process::id()));
        marker.push(identity.as_os_str());
        // Set while no other thread runs: every command takes the lock before its spinners
        std::env::set_var(HELD_ENV, marker);
        Ok(Self {
            _file: Some(file),
            on_drop,
        })
    }
}

impl Drop for RepoLock {
    fn drop(&mut self) {
        // add and create release the lock while their spinner thread ticks. That thread reads
        // the environment only through std::env, whose lock orders it with this change; a
        // dependency calling libc getenv from it directly would race here
        match std::mem::replace(&mut self.on_drop, MarkerOnDrop::Keep) {
            MarkerOnDrop::Keep => {}
            MarkerOnDrop::Remove => std::env::remove_var(HELD_ENV),
            MarkerOnDrop::Restore(previous) => std::env::set_var(HELD_ENV, previous),
        }
    }
}

/// Whether `marker` (`<pid>:<common git dir>`) names `identity` and a process still running
fn held_by_live_process(marker: &OsStr, identity: &Path) -> bool {
    let marker = marker.to_string_lossy();
    let Some((pid, dir)) = marker.split_once(':') else {
        return false;
    };
    dir == identity.to_string_lossy() && pid.parse::<u32>().is_ok_and(is_running)
}

#[cfg(unix)]
fn is_running(pid: u32) -> bool {
    // The shell's kill: a standalone kill binary is missing from some minimal systems.
    // A process of another user refuses the signal but is still running.
    const PROBE: &str = r#"err=$(kill -0 "$1" 2>&1) || case $err in *ermit*) ;; *) exit 1 ;; esac"#;
    pid > 0
        && std::process::Command::new("sh")
            .args(["-c", PROBE, "sh", &pid.to_string()])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
}

#[cfg(not(unix))]
const fn is_running(_pid: u32) -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lock_is_exclusive_until_dropped() {
        let dir = tempfile::tempdir().unwrap();
        let lock = RepoLock::acquire(dir.path()).unwrap();
        let other = File::options()
            .write(true)
            .open(dir.path().join(LOCK_FILE_NAME))
            .unwrap();
        assert!(matches!(other.try_lock(), Err(TryLockError::WouldBlock)));
        drop(lock);
        // A process another test forks keeps a copy of the descriptor until it execs
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        loop {
            match other.try_lock() {
                Ok(()) => break,
                Err(TryLockError::WouldBlock) if std::time::Instant::now() < deadline => {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
                Err(error) => panic!("lock never released: {error}"),
            }
        }
    }

    #[test]
    fn missing_directory_is_an_error_naming_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let error = RepoLock::acquire(&dir.path().join("absent"))
            .err()
            .unwrap()
            .to_string();
        assert!(error.contains("ofsht.lock"), "{error}");
    }
}
