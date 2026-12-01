#[cfg(feature = "native")]
use std::fs;
#[cfg(feature = "native")]
use std::path::PathBuf;

/// A stable identity for this machine. Portable; hosts provide the source.
pub trait MachineId {
    fn get_or_create(&self) -> String;
}

/// Native machine identity: /etc/machine-id, else a stored random id.
#[cfg(feature = "native")]
pub struct OsMachineId {
    state_dir: PathBuf,
}

#[cfg(feature = "native")]
impl OsMachineId {
    pub fn new(state_dir: PathBuf) -> Self {
        Self { state_dir }
    }

    fn ensure_dir(&self) {
        let _ = fs::create_dir_all(&self.state_dir);
    }
}

#[cfg(feature = "native")]
impl MachineId for OsMachineId {
    fn get_or_create(&self) -> String {
        self.ensure_dir();
        // Linux: prefer /etc/machine-id if readable
        #[cfg(target_os = "linux")]
        {
            if let Ok(s) = fs::read_to_string("/etc/machine-id") {
                let id = s.trim().to_string();
                if !id.is_empty() {
                    return id;
                }
            }
        }
        // Android: prefer app-private stored id (no universal file)
        #[cfg(target_os = "android")]
        {
            let path = self.state_dir.join("machine-id");
            if let Ok(s) = fs::read_to_string(&path) {
                let id = s.trim().to_string();
                if !id.is_empty() {
                    return id;
                }
            }
            let id = uuid::Uuid::new_v4().to_string();
            let _ = fs::write(&path, format!("{}\n", id));
            return id;
        }
        // Fallback: store in state dir
        let path = self.state_dir.join("machine-id");
        if let Ok(s) = fs::read_to_string(&path) {
            let id = s.trim().to_string();
            if !id.is_empty() {
                return id;
            }
        }
        let id = uuid::Uuid::new_v4().to_string();
        let _ = fs::write(&path, format!("{}\n", id));
        id
    }
}
