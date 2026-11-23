use ragbaz_unit_core::{BridgeRegisterReq, BridgeRegisterResp, BridgeToFc, EventState};

#[test]
fn registration_returns_only_the_current_secret() {
    let response: BridgeRegisterResp =
        serde_json::from_str(r#"{"key":"synthetic-test-key"}"#).unwrap();
    assert_eq!(
        serde_json::to_value(response).unwrap(),
        serde_json::json!({"key":"synthetic-test-key"})
    );
    assert!(serde_json::from_str::<BridgeRegisterResp>(
        r#"{"key":"test","bridge_uuid":"internal"}"#
    )
    .is_err());
}

#[test]
fn registration_requires_bootstrap_token_and_proof() {
    assert!(
        serde_json::from_value::<BridgeRegisterReq>(serde_json::json!({
            "machine_id":"installation", "os":"linux", "arch":"aarch64"
        }))
        .is_err()
    );
}

#[test]
fn state_report_has_retry_identity_and_typed_plugin_response() {
    let frame = BridgeToFc::EventState {
        sequence: 42,
        event_uuid: "event".into(),
        ts: 0,
        state: EventState::CompletedWith {
            plugin_id: "camera".into(),
            response_uuid: "response".into(),
        },
    };
    let value = serde_json::to_value(&frame).unwrap();
    assert_eq!(value["state"]["status"], "completed_with");
    assert_eq!(value["sequence"], 42);
    assert!(serde_json::from_value::<BridgeToFc>(value).is_ok());
}
