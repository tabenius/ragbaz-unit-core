//! The null host: a `ragbaz:host` provider with no capabilities.
//!
//! Composed into a component that imports `ragbaz:host`, it satisfies every
//! import so the component instantiates anywhere, and every call reports
//! `unavailable`. It never fakes randomness, time, identity or storage.
wit_bindgen::generate!({ path: "../../wit", world: "provider" });

use exports::ragbaz::host::{capabilities, clock, entropy, http, identity, object_store};
use ragbaz::host::types::HostError;

struct Null;

fn none(capability: &str) -> HostError {
    HostError::Unavailable(format!("null host provides no {capability}"))
}

impl capabilities::Guest for Null {
    fn query() -> capabilities::Offered {
        capabilities::Offered {
            entropy: false,
            wall_clock: false,
            monotonic_clock: false,
            object_store: false,
            http: false,
            identity: false,
        }
    }
}

impl entropy::Guest for Null {
    fn secure_bytes(_: u32) -> Result<Vec<u8>, HostError> {
        Err(none("entropy"))
    }
}

impl clock::Guest for Null {
    fn now_ms() -> Result<i64, HostError> {
        Err(none("wall clock"))
    }
    fn monotonic_ns() -> Result<u64, HostError> {
        Err(none("monotonic clock"))
    }
}

impl object_store::Guest for Null {
    fn capabilities() -> Result<object_store::StoreCapabilities, HostError> {
        Err(none("object store"))
    }
    fn put(_: String, _: Vec<u8>) -> Result<object_store::ObjectMeta, HostError> {
        Err(none("object store"))
    }
    fn put_if_absent(_: String, _: Vec<u8>) -> Result<(bool, object_store::ObjectMeta), HostError> {
        Err(none("object store"))
    }
    fn get(_: String) -> Result<Option<Vec<u8>>, HostError> {
        Err(none("object store"))
    }
    fn get_range(_: String, _: u64, _: u64) -> Result<Option<Vec<u8>>, HostError> {
        Err(none("object store"))
    }
    fn head(_: String) -> Result<Option<object_store::ObjectMeta>, HostError> {
        Err(none("object store"))
    }
    fn list_prefix(_: String, _: u32) -> Result<Vec<object_store::ObjectMeta>, HostError> {
        Err(none("object store"))
    }
    fn delete(_: String) -> Result<bool, HostError> {
        Err(none("object store"))
    }
}

impl http::Guest for Null {
    fn fetch(_: http::Request) -> Result<http::Response, HostError> {
        Err(none("http"))
    }
}

impl identity::Guest for Null {
    fn machine_id() -> Result<String, HostError> {
        Err(none("machine identity"))
    }
}

export!(Null);
