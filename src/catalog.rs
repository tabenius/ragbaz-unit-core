use serde::{Deserialize, Serialize};

/// Incremental sync cursor semantics (matches Falcon plugin catalog).
/// `d=0` means full sync; otherwise `d` is a datetime watermark.
/// Watermark advances only on the final page and is monotonic: max(now, last+1ms).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SyncRequest {
    pub d: Option<String>,
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SyncPage<T> {
    pub items: Vec<T>,
    pub has_more: bool,
    pub next_cursor: Option<String>,
    pub watermark: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DeliveryStatus {
    Active,
    Deleted,
    Revoked,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VersionSelector;

impl VersionSelector {
    pub const LATEST: &'static str = "latest";
    pub const LATEST_1: &'static str = "latest-1";
    pub const LATEST_2: &'static str = "latest-2";

    pub fn is_alias(s: &str) -> bool {
        matches!(s, Self::LATEST | Self::LATEST_1 | Self::LATEST_2)
    }
}

/// Plugin manifest contract (metadata only; no executable code).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PluginManifest {
    pub plugin_id: String,
    pub version: String,
    pub min_core: Option<String>,
    pub dependencies: Vec<PluginDependency>,
    pub capabilities: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PluginDependency {
    pub plugin_id: String,
    pub minimum_version: String,
}
