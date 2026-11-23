use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub event_uuid: String,
    pub guids: Vec<String>,
    pub r#type: String,
    pub priority: i32,
    pub ttl_ms: Option<u64>,
    pub payload: Value,
    pub created_at: i64,
    pub max_age_days: Option<u32>, // GC hint; 7 default policy but also size/prio dependent
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum EventState {
    Waiting,
    Posted,
    AcceptedBy {
        plugin_id: String,
    },
    ProcessingBy {
        plugin_id: String,
    },
    CompletedWith {
        plugin_id: String,
        response_uuid: String,
    },
    FailedBy {
        plugin_id: String,
        error: String,
    },
    NoHandler,
    IgnoredBy {
        plugin_id: String,
    },
    Expired,
    Revoked,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Promise {
    pub event_uuid: String,
    pub plugin_id: String,
    pub accepted_at: i64,
    pub expires_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlobStore {
    Bridge,
    FalconR2,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlobRef {
    pub sha256: String,
    pub size: u64,
    pub store: BlobStore,
    pub key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResponseMeta {
    pub response_uuid: String,
    pub event_uuid: String,
    pub plugin_id: String,
    pub guids: Vec<String>,
    pub r#type: String,
    pub size_bytes: u64,
    pub sha256: String,
    pub blob_refs: Vec<BlobRef>,
    pub created_at: i64,
    pub meta: Value,
    pub expires_at: Option<i64>, // GC: 7 days default but size/prio dependent
}
