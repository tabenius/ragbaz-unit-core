//! Host facts that may be unknown, unsupported or withheld.
//!
//! `UnitCaps` requires every field, which browser and edge hosts cannot
//! always know or may not be allowed to disclose. `HostFacts` states each
//! fact's status explicitly, matching `ragbaz:host`'s `unavailable` and
//! `denied`. Nothing is invented to fill a gap.
use crate::caps::UnitCaps;
use serde::{Deserialize, Serialize};

/// One fact about a host and why it may be missing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", content = "value", rename_all = "snake_case")]
pub enum Fact<T> {
    Known(T),
    /// The host could look but did not find out.
    Unknown,
    /// This kind of host has no such fact (for example, a browser's hostname).
    Unsupported,
    /// The host knows but policy withholds it.
    Denied,
}

impl<T> Fact<T> {
    pub fn known(&self) -> Option<&T> {
        match self {
            Self::Known(value) => Some(value),
            _ => None,
        }
    }

    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Fact<U> {
        match self {
            Self::Known(value) => Fact::Known(f(value)),
            Self::Unknown => Fact::Unknown,
            Self::Unsupported => Fact::Unsupported,
            Self::Denied => Fact::Denied,
        }
    }
}

impl<T> From<Option<T>> for Fact<T> {
    fn from(value: Option<T>) -> Self {
        value.map_or(Self::Unknown, Self::Known)
    }
}

/// `UnitCaps` with an explicit status per fact. Byte counts stay below 2^53
/// in practice and serialize as JSON numbers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HostFacts {
    pub os: Fact<String>,
    pub arch: Fact<String>,
    pub hostname: Fact<String>,
    pub cores: Fact<u32>,
    pub mem_total_bytes: Fact<u64>,
    pub mem_free_bytes: Fact<u64>,
    pub disk_free_bytes: Fact<u64>,
    pub gpu: Fact<String>,
    pub sensors: Fact<Vec<String>>,
    pub network: Fact<Vec<String>>,
    pub has_mic: Fact<bool>,
    pub has_camera: Fact<bool>,
}

impl HostFacts {
    /// Nothing known: the starting point for a host that probes selectively.
    pub fn unknown() -> Self {
        Self {
            os: Fact::Unknown,
            arch: Fact::Unknown,
            hostname: Fact::Unknown,
            cores: Fact::Unknown,
            mem_total_bytes: Fact::Unknown,
            mem_free_bytes: Fact::Unknown,
            disk_free_bytes: Fact::Unknown,
            gpu: Fact::Unknown,
            sensors: Fact::Unknown,
            network: Fact::Unknown,
            has_mic: Fact::Unknown,
            has_camera: Fact::Unknown,
        }
    }

    /// The legacy record, only when every mandatory fact is known; `None`
    /// rather than an invented hostname, size or count.
    pub fn to_legacy(&self) -> Option<UnitCaps> {
        Some(UnitCaps {
            os: self.os.known()?.clone(),
            arch: self.arch.known()?.clone(),
            hostname: self.hostname.known()?.clone(),
            cores: *self.cores.known()?,
            mem_total_bytes: *self.mem_total_bytes.known()?,
            mem_free_bytes: *self.mem_free_bytes.known()?,
            disk_free_bytes: *self.disk_free_bytes.known()?,
            gpu: self.gpu.known().cloned(),
            sensors: self.sensors.known()?.clone(),
            network: self.network.known()?.clone(),
            has_mic: *self.has_mic.known()?,
            has_camera: *self.has_camera.known()?,
        })
    }
}

impl From<UnitCaps> for HostFacts {
    /// A legacy record claims every field; only `gpu: None` is ambiguous
    /// (no GPU, or not known) and becomes `Unknown`.
    fn from(caps: UnitCaps) -> Self {
        Self {
            os: Fact::Known(caps.os),
            arch: Fact::Known(caps.arch),
            hostname: Fact::Known(caps.hostname),
            cores: Fact::Known(caps.cores),
            mem_total_bytes: Fact::Known(caps.mem_total_bytes),
            mem_free_bytes: Fact::Known(caps.mem_free_bytes),
            disk_free_bytes: Fact::Known(caps.disk_free_bytes),
            gpu: caps.gpu.into(),
            sensors: Fact::Known(caps.sensors),
            network: Fact::Known(caps.network),
            has_mic: Fact::Known(caps.has_mic),
            has_camera: Fact::Known(caps.has_camera),
        }
    }
}

/// Hosts that can say what they do not know.
pub trait FactProbe {
    fn facts(&self) -> HostFacts;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statuses_serialize_explicitly_and_legacy_is_never_invented() {
        let mut facts = HostFacts::unknown();
        facts.os = Fact::Known("browser".into());
        facts.hostname = Fact::Unsupported;
        facts.disk_free_bytes = Fact::Denied;
        let json = serde_json::to_value(&facts).unwrap();
        assert_eq!(json["os"], serde_json::json!({"state": "known", "value": "browser"}));
        assert_eq!(json["hostname"], serde_json::json!({"state": "unsupported"}));
        assert_eq!(json["disk_free_bytes"], serde_json::json!({"state": "denied"}));
        assert_eq!(serde_json::from_value::<HostFacts>(json).unwrap(), facts);
        assert!(facts.to_legacy().is_none());
    }

    #[test]
    fn legacy_round_trip_keeps_values_and_marks_missing_gpu_unknown() {
        let caps = UnitCaps {
            os: "linux".into(), arch: "x86_64".into(), hostname: "h".into(), cores: 8,
            mem_total_bytes: 1 << 34, mem_free_bytes: 1 << 33, disk_free_bytes: 1 << 40,
            gpu: None, sensors: vec![], network: vec!["eth0".into()], has_mic: false, has_camera: false,
        };
        let facts = HostFacts::from(caps.clone());
        assert_eq!(facts.gpu, Fact::Unknown);
        let back = facts.to_legacy().unwrap();
        assert_eq!((back.hostname, back.cores, back.disk_free_bytes), (caps.hostname, caps.cores, caps.disk_free_bytes));
    }
}
