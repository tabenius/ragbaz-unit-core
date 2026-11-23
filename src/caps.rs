use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnitCaps {
    pub os: String,
    pub arch: String,
    pub hostname: String,
    pub cores: u32,
    pub mem_total_bytes: u64,
    pub mem_free_bytes: u64,
    pub disk_free_bytes: u64,
    pub gpu: Option<String>,
    pub sensors: Vec<String>,
    pub network: Vec<String>,
    pub has_mic: bool,
    pub has_camera: bool,
}

pub trait CapProbe {
    fn probe(&self) -> UnitCaps;
}
