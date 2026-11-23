use crate::caps::UnitCaps;
use crate::event::{Event, EventState, ResponseMeta};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FcToBridge {
    Event { event: Event },
    RotateKey { next_key: String },
    Ping { ts: i64 },
    Ack { ok: bool, req_id: String },
    Admitted { guids: Vec<String> }, // guids are opaque; bridge stores as-is
    RevokeGuid { guid: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum BridgeToFc {
    Heartbeat {
        ts: i64,
    },
    CapsUpdate {
        caps: UnitCaps,
    },
    EventState {
        sequence: i64,
        event_uuid: String,
        state: EventState,
        ts: i64,
    },
    EventSeen {
        event_uuid: String,
        ts: i64,
    },
    ResponseMeta {
        meta: ResponseMeta,
    },
    BlobUploaded {
        response_uuid: String,
        blob_ref: crate::event::BlobRef,
    },
    Error {
        msg: String,
        req_id: Option<String>,
    },
    Pong {
        ts: i64,
    },
    CapabilitiesRefresh {
        ts: i64,
    },
}

#[derive(Clone, Serialize, Deserialize)]
pub struct BridgeRegisterReq {
    pub machine_id: String,
    pub os: String,
    pub arch: String,
    pub pow: PowProof,
    pub pre_shared: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowProof {
    pub challenge: String,
    pub nonce: String,
    pub solution: String,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BridgeRegisterResp {
    pub key: String,
}
