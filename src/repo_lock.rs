//! Repository lock that serializes the commands whose checks guard a change

use anyhow::{Context, Result};
use std::fs::{File, TryLockError};
use std::path::Path;

/// File name of the lock, kept in the repository's common Git directory
pub const LOCK_FILE_NAME: &str = "ofsht.lock";

/// An exclusive advisory lock on `<common git dir>/ofsht.lock`, released when dropped
///
/// Git takes no lock between finding that no worktree has a branch and checking it out, so
/// two commands that check at the same time both pass. The operating system releases the
/// lock when its holder exits, so a crashed process leaves nothing to clean up, and the
/// file itself stays in place: deleting it would let a waiter lock a file nobody else opens.
#[must_use = "the lock is released when it is dropped"]
pub struct RepoLock {
    _file: File,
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
        Ok(Self { _file: file })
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
