//! Transactional inbox semantics, independent of SQLite and the transport.
use crate::{Event, EventState};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Change {
    pub sequence: i64,
    pub event_uuid: String,
    pub state: EventState,
}

/// Each call is a transaction boundary. Receipt and Waiting must commit
/// together before dispatch. Sequences belong to one enrolled inbox;
/// acknowledging one does not acknowledge another. Delivery is at-least-once.
/// Implementations must not claim durability merely because they implement
/// this trait. Consumers must independently deduplicate their side effects.
/// Guarantees of the selected inbox backend. None is an unspecified limit,
/// not an unlimited object size. Integrity checks do not imply recovery.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct InboxCapabilities {
    pub atomic_create_if_absent: bool,
    pub durable_publication: bool,
    pub range_reads: bool,
    pub transactions: bool,
    pub maximum_object_bytes: Option<u64>,
    pub encrypted_at_rest: bool,
    pub independent_recovery: bool,
    pub resumable: bool,
}

pub trait TransactionalInbox {
    type Error;
    fn capabilities(&self) -> InboxCapabilities;
    fn receive(&mut self, event: &Event) -> Result<bool, Self::Error>;
    fn record(&mut self, event_uuid: &str, state: EventState) -> Result<bool, Self::Error>;
    fn replay(&self, after_uuid: &str, limit: u32) -> Result<Vec<Event>, Self::Error>;
    fn pending(&self, limit: u32) -> Result<Vec<Change>, Self::Error>;
    fn acknowledge(&mut self, sequence: i64) -> Result<(), Self::Error>;
}
