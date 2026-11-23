use ragbaz_unit_core::{Event, EventState};
use ragbaz_unit_core::{Inbox, InboxError};

fn event() -> Event {
    Event {
        event_uuid: "00000000-0000-4000-8000-000000000001".into(),
        guids: vec!["opaque".into()],
        r#type: "plugin.install".into(),
        priority: 0,
        ttl_ms: None,
        payload: serde_json::json!({"plugins": []}),
        created_at: 0,
        max_age_days: None,
    }
}

#[test]
fn receipt_and_changes_survive_restart_without_duplicates() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("inbox.db");
    {
        let mut inbox = Inbox::open(&path).unwrap();
        assert!(inbox.receive(&event()).unwrap());
        assert!(!inbox.receive(&event()).unwrap());
        assert!(inbox
            .record(&event().event_uuid, EventState::Posted)
            .unwrap());
        assert!(!inbox
            .record(&event().event_uuid, EventState::Posted)
            .unwrap());
    }
    let mut inbox = Inbox::open(&path).unwrap();
    assert!(!inbox.receive(&event()).unwrap());
    assert_eq!(inbox.replay("", 100).unwrap().len(), 1);
    let changes = inbox.pending(100).unwrap();
    assert_eq!(changes.len(), 2);
    inbox.acknowledge(changes[0].sequence).unwrap();
    drop(inbox);
    assert_eq!(Inbox::open(&path).unwrap().pending(100).unwrap().len(), 1);
}

#[test]
fn uuid_content_conflicts_and_unknown_changes_are_rejected() {
    let mut inbox = Inbox::open(":memory:").unwrap();
    inbox.receive(&event()).unwrap();
    let mut altered = event();
    altered.payload = serde_json::json!({"different": true});
    assert!(matches!(inbox.receive(&altered), Err(InboxError::Conflict)));
    altered.event_uuid = "invalid".into();
    assert!(matches!(inbox.receive(&altered), Err(InboxError::InvalidUuid)));
    assert!(matches!(
        inbox.record("missing", EventState::Posted),
        Err(InboxError::UnknownEvent)
    ));
    assert_eq!(inbox.pending(100).unwrap().len(), 1);
}

#[test]
fn plugins_respond_independently_to_one_broadcast() {
    let mut inbox = Inbox::open(":memory:").unwrap();
    inbox.receive(&event()).unwrap();
    for plugin in ["camera", "logger"] {
        assert!(inbox
            .record(
                &event().event_uuid,
                EventState::AcceptedBy {
                    plugin_id: plugin.into()
                }
            )
            .unwrap());
    }
    assert_eq!(inbox.pending(100).unwrap().len(), 3);
}
