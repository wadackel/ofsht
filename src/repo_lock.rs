//! Repository lock that serializes the commands whose checks guard a change

use anyhow::{Context, Result};
use std::fs::{File, TryLockError};
use std::path::Path;

/// File name of the lock, kept in the repository's common Git directory
pub const LOCK_FILE_NAME: &str = "ofsht.lock";

/// Environment variable naming the common Git directory whose lock an ancestor process holds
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
    sets_marker: bool,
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
        // A hook started under the lock runs while its parent waits for it to exit, so
        // waiting for the parent's lock would never end
        if std::env::var_os(HELD_ENV).is_some_and(|held| Path::new(&held) == identity) {
            return Ok(Self {
                _file: None,
                sets_marker: false,
            });
        }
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
                eprintln!("Waiting for another ofsht command to finish in this repository");
                file.lock().with_context(failed)?;
            }
            // Some network and FUSE filesystems refuse flock; failing there would stop
            // switch and rm outright, where they worked before the lock existed
            Err(TryLockError::Error(error)) => eprintln!(
                "Warning: {}: {error}; continuing without the lock",
                failed()
            ),
        }
        // Set while no other thread runs: rm and switch take the lock before their spinners
        std::env::set_var(HELD_ENV, &identity);
        Ok(Self {
            _file: Some(file),
            sets_marker: true,
        })
    }
}

impl Drop for RepoLock {
    fn drop(&mut self) {
        if self.sets_marker {
            std::env::remove_var(HELD_ENV);
        }
    }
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
