use ragbaz_unit_core::{Event, EventState, Inbox, TransactionalInbox};
use serde_json::Value;

#[test]
fn shared_transaction_fixture() {
    let v: Value = serde_json::from_str(include_str!("../contracts/inbox.v1.fixture.json")).unwrap();
    let event: Event = serde_json::from_value(v["event"].clone()).unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("inbox.db");
    {
        let mut inbox = Inbox::open(&path).unwrap();
        let db: &mut dyn TransactionalInbox<Error = ragbaz_unit_core::InboxError> = &mut inbox;
        assert!(db.receive(&event).unwrap());
        assert!(!db.receive(&event).unwrap());
        let mut conflict = event.clone();
        conflict.payload = v["conflict_payload"].clone();
        assert!(db.receive(&conflict).is_err());
        for value in v["states"].as_array().unwrap() {
            let state: EventState = serde_json::from_value(value.clone()).unwrap();
            assert!(db.record(&event.event_uuid, state.clone()).unwrap());
            assert!(!db.record(&event.event_uuid, state).unwrap());
        }
    }
    let mut inbox = Inbox::open(&path).unwrap();
    assert_eq!(inbox.replay("", 100).unwrap().len(), 1);
    let pending = inbox.pending(100).unwrap();
    assert_eq!(pending.len() as u64, v["expected_pending_before_ack"].as_u64().unwrap());
    assert_eq!(pending[0].state, EventState::Waiting);
    inbox.acknowledge(pending[0].sequence).unwrap();
    assert_eq!(inbox.pending(100).unwrap().len() as u64, v["expected_pending_after_ack"].as_u64().unwrap());
}
