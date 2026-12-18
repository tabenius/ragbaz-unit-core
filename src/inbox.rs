use crate::{Event, EventState};
use rusqlite::{params, Connection, OptionalExtension};
pub use crate::inbox_contract::Change;
use crate::inbox_contract::{InboxCapabilities, TransactionalInbox};
use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("invalid event UUID")]
    InvalidUuid,
    #[error("event UUID reused with different content")]
    Conflict,
    #[error("unknown event")]
    UnknownEvent,
}

pub struct Inbox(Connection);

impl Inbox {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, Error> {
        let db = Connection::open(path)?;
        db.busy_timeout(std::time::Duration::from_secs(5))?;
        db.execute_batch(
            "PRAGMA foreign_keys=ON;
             PRAGMA journal_mode=WAL;
             PRAGMA synchronous=FULL;
             CREATE TABLE IF NOT EXISTS inbox (
                 event_uuid TEXT PRIMARY KEY, body TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS changes (
                 sequence INTEGER PRIMARY KEY AUTOINCREMENT,
                 event_uuid TEXT NOT NULL REFERENCES inbox(event_uuid),
                 state TEXT NOT NULL, acknowledged INTEGER NOT NULL DEFAULT 0,
                 UNIQUE(event_uuid, state)
             );",
        )?;
        Ok(Self(db))
    }

    /// Persist receipt and its Waiting acknowledgement atomically, before bus delivery.
    /// Redelivery is allowed; changing content under an existing UUID is not.
    pub fn receive(&mut self, event: &Event) -> Result<bool, Error> {
        let id = uuid::Uuid::parse_str(&event.event_uuid).map_err(|_| Error::InvalidUuid)?;
        if id.to_string() != event.event_uuid {
            return Err(Error::InvalidUuid);
        }
        let body = serde_json::to_string(event)?;
        let tx = self
            .0
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let existing: Option<String> = tx
            .query_row(
                "SELECT body FROM inbox WHERE event_uuid=?",
                [&event.event_uuid],
                |r| r.get(0),
            )
            .optional()?;
        if let Some(existing) = existing {
            if serde_json::from_str::<serde_json::Value>(&existing)? != serde_json::to_value(event)?
            {
                return Err(Error::Conflict);
            }
            return Ok(false);
        }
        tx.execute(
            "INSERT INTO inbox VALUES (?,?)",
            params![event.event_uuid, body],
        )?;
        tx.execute(
            "INSERT INTO changes(event_uuid,state) VALUES (?,?)",
            params![
                event.event_uuid,
                serde_json::to_string(&EventState::Waiting)?
            ],
        )?;
        tx.commit()?;
        Ok(true)
    }

    /// Plugin changes are additive; one plugin never completes the entire broadcast.
    pub fn record(&mut self, event_uuid: &str, state: EventState) -> Result<bool, Error> {
        let exists: bool = self.0.query_row(
            "SELECT EXISTS(SELECT 1 FROM inbox WHERE event_uuid=?)",
            [event_uuid],
            |r| r.get(0),
        )?;
        if !exists {
            return Err(Error::UnknownEvent);
        }
        Ok(self.0.execute(
            "INSERT OR IGNORE INTO changes(event_uuid,state) VALUES (?,?)",
            params![event_uuid, serde_json::to_string(&state)?],
        )? == 1)
    }

    /// Replay after restart too. Consumers must deduplicate their own side effects.
    pub fn replay(&self, after_uuid: &str, limit: u32) -> Result<Vec<Event>, Error> {
        let mut stmt = self
            .0
            .prepare("SELECT body FROM inbox WHERE event_uuid>? ORDER BY event_uuid LIMIT ?")?;
        let rows = stmt.query_map(params![after_uuid, limit.min(100)], |r| {
            r.get::<_, String>(0)
        })?;
        rows.map(|row| Ok(serde_json::from_str(&row?)?)).collect()
    }

    /// Send on change, retry until Falcon explicitly acknowledges this sequence.
    pub fn pending(&self, limit: u32) -> Result<Vec<Change>, Error> {
        let mut stmt = self.0.prepare("SELECT sequence,event_uuid,state FROM changes WHERE acknowledged=0 ORDER BY sequence LIMIT ?")?;
        let rows = stmt.query_map([limit.min(100)], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get::<_, String>(2)?))
        })?;
        rows.map(|row| {
            let (sequence, event_uuid, state) = row?;
            Ok(Change {
                sequence,
                event_uuid,
                state: serde_json::from_str(&state)?,
            })
        })
        .collect()
    }

    pub fn acknowledge(&mut self, sequence: i64) -> Result<(), Error> {
        self.0.execute(
            "UPDATE changes SET acknowledged=1 WHERE sequence=?",
            [sequence],
        )?;
        Ok(())
    }
}

impl TransactionalInbox for Inbox {
    type Error = Error;
    fn capabilities(&self) -> InboxCapabilities {
        InboxCapabilities {
            atomic_create_if_absent: true,
            // WAL/FULL is requested, but actual filesystem persistence is unqualified.
            durable_publication: false,
            range_reads: false,
            transactions: true,
            maximum_object_bytes: None,
            encrypted_at_rest: false,
            independent_recovery: false,
            resumable: true,
        }
    }
    fn receive(&mut self, event: &Event) -> Result<bool, Error> {
        Inbox::receive(self, event)
    }
    fn record(&mut self, event_uuid: &str, state: EventState) -> Result<bool, Error> {
        Inbox::record(self, event_uuid, state)
    }
    fn replay(&self, after_uuid: &str, limit: u32) -> Result<Vec<Event>, Error> {
        Inbox::replay(self, after_uuid, limit)
    }
    fn pending(&self, limit: u32) -> Result<Vec<Change>, Error> {
        Inbox::pending(self, limit)
    }
    fn acknowledge(&mut self, sequence: i64) -> Result<(), Error> {
        Inbox::acknowledge(self, sequence)
    }
}
