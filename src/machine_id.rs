//! Machine and installation identity.
//!
//! `try_get_or_create` either returns an identity that is durably stored (or
//! provided by the OS) or reports why it cannot. `get_or_create` keeps its
//! original infallible contract for existing callers: when storage fails it
//! still returns an id, which is then not stable across restarts.
#[cfg(feature = "native")]
use std::fs;
#[cfg(feature = "native")]
use std::io::Write;
#[cfg(feature = "native")]
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum MachineIdError {
    /// This host cannot provide or store an identity.
    #[error("machine identity unavailable: {0}")]
    Unavailable(String),
    /// A stored identity exists but is not valid; it is never silently replaced.
    #[error("stored machine identity is invalid: {0}")]
    Invalid(String),
    /// Storing a new identity failed; no unsaved identity is returned.
    #[error("storing machine identity failed: {0}")]
    Store(String),
}

/// A stable identity for this machine or installation. Portable; hosts provide the source.
pub trait MachineId {
    fn get_or_create(&self) -> String;

    /// Durable form: never returns an identity that a restart would lose.
    fn try_get_or_create(&self) -> Result<String, MachineIdError> {
        Ok(self.get_or_create())
    }
}

/// Printable ASCII, 1..=128 bytes: what a stored identity may contain.
pub fn valid_identity(id: &str) -> bool {
    (1..=128).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_graphic())
}

/// Native identity: the OS machine id when configured (Linux
/// `/etc/machine-id`), else a random id stored once under `state_dir`.
#[cfg(feature = "native")]
pub struct OsMachineId {
    state_dir: PathBuf,
    system_id: Option<PathBuf>,
}

#[cfg(feature = "native")]
impl OsMachineId {
    /// Prefers the OS machine id on Linux, as before.
    pub fn new(state_dir: PathBuf) -> Self {
        let system_id = if cfg!(target_os = "linux") {
            Some(PathBuf::from("/etc/machine-id"))
        } else {
            None
        };
        Self { state_dir, system_id }
    }

    /// An installation identity stored under `state_dir` only: not derived
    /// from, and not linkable to, the OS or hardware fingerprint.
    pub fn installation(state_dir: PathBuf) -> Self {
        Self { state_dir, system_id: None }
    }

    fn stored(&self) -> Result<Option<String>, MachineIdError> {
        let path = self.state_dir.join("machine-id");
        match fs::read_to_string(&path) {
            Ok(text) => {
                let id = text.trim();
                if valid_identity(id) {
                    Ok(Some(id.to_owned()))
                } else {
                    Err(MachineIdError::Invalid(path.display().to_string()))
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(MachineIdError::Unavailable(format!("{}: {e}", path.display()))),
        }
    }

    /// Write a new id atomically and without clobbering a concurrent writer:
    /// temporary file, fsync, then a hard link that fails if the id exists.
    fn create(&self) -> Result<String, MachineIdError> {
        let store = |what: &str, e: std::io::Error| MachineIdError::Store(format!("{what}: {e}"));
        fs::create_dir_all(&self.state_dir).map_err(|e| store("create state directory", e))?;
        let target = self.state_dir.join("machine-id");
        let id = uuid::Uuid::new_v4().to_string();
        let temporary = self.state_dir.join(format!(".machine-id.{id}.tmp"));
        let result = (|| {
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temporary)
                .map_err(|e| store("create temporary", e))?;
            file.write_all(format!("{id}\n").as_bytes()).map_err(|e| store("write", e))?;
            file.sync_all().map_err(|e| store("sync", e))?;
            match fs::hard_link(&temporary, &target) {
                Ok(()) => {}
                // Another process stored an id first: that one wins.
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(_) => publish_without_links(&temporary, &target).map_err(|e| store("publish", e))?,
            }
            sync_directory(&self.state_dir);
            Ok(())
        })();
        let _ = fs::remove_file(&temporary);
        result?;
        self.stored()?.ok_or_else(|| MachineIdError::Store("identity vanished after publication".into()))
    }
}

/// Filesystems without hard links: publish only if still absent (single writer).
#[cfg(feature = "native")]
fn publish_without_links(temporary: &Path, target: &Path) -> std::io::Result<()> {
    if target.exists() {
        return Ok(());
    }
    fs::rename(temporary, target)
}

#[cfg(feature = "native")]
fn sync_directory(directory: &Path) {
    #[cfg(unix)]
    if let Ok(handle) = fs::File::open(directory) {
        let _ = handle.sync_all();
    }
    #[cfg(not(unix))]
    let _ = directory;
}

#[cfg(feature = "native")]
impl MachineId for OsMachineId {
    fn get_or_create(&self) -> String {
        // Compatibility: an unsaved id when storage fails (not stable).
        self.try_get_or_create()
            .unwrap_or_else(|_| uuid::Uuid::new_v4().to_string())
    }

    fn try_get_or_create(&self) -> Result<String, MachineIdError> {
        if let Some(path) = &self.system_id {
            if let Ok(text) = fs::read_to_string(path) {
                let id = text.trim();
                if valid_identity(id) {
                    return Ok(id.to_owned());
                }
            }
        }
        match self.stored()? {
            Some(id) => Ok(id),
            None => self.create(),
        }
    }
}

#[cfg(all(test, feature = "native"))]
mod tests {
    use super::*;

    #[test]
    fn installation_identity_is_stored_once_and_stable() {
        let dir = tempfile::tempdir().unwrap();
        let first = OsMachineId::installation(dir.path().join("state")).try_get_or_create().unwrap();
        let again = OsMachineId::installation(dir.path().join("state")).try_get_or_create().unwrap();
        assert_eq!(first, again);
        assert!(valid_identity(&first));
        assert!(fs::read_dir(dir.path().join("state")).unwrap().count() == 1, "no temporaries left");
    }

    #[test]
    fn a_corrupt_identity_is_reported_not_replaced() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("machine-id"), "not valid\u{7}\n").unwrap();
        let ids = OsMachineId::installation(dir.path().to_path_buf());
        assert!(matches!(ids.try_get_or_create(), Err(MachineIdError::Invalid(_))));
        assert_eq!(fs::read_to_string(dir.path().join("machine-id")).unwrap(), "not valid\u{7}\n");
    }

    #[cfg(unix)]
    #[test]
    fn unwritable_storage_fails_instead_of_returning_an_unsaved_id() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o500)).unwrap();
        if fs::write(dir.path().join("probe"), b"x").is_ok() {
            return; // running as root: permissions do not bind
        }
        let ids = OsMachineId::installation(dir.path().join("state"));
        assert!(matches!(ids.try_get_or_create(), Err(MachineIdError::Store(_))));
        assert!(!ids.get_or_create().is_empty(), "legacy call still answers");
        fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).unwrap();
    }
}
