use ragbaz_unit_core::{DeliveryStatus, PluginDependency, PluginManifest, SyncRequest, VersionSelector};

#[test]
fn version_selector_aliases_are_stable() {
    assert!(VersionSelector::is_alias("latest"));
    assert!(VersionSelector::is_alias("latest-1"));
    assert!(VersionSelector::is_alias("latest-2"));
    assert!(!VersionSelector::is_alias("1.2.3"));
}

#[test]
fn sync_request_and_manifest_roundtrip() {
    let req = SyncRequest { d: Some("0".into()), cursor: None };
    let v = serde_json::to_value(&req).unwrap();
    assert_eq!(v["d"], "0");
    let m = PluginManifest {
        plugin_id: "p".into(), version: "1.0.0".into(), min_core: Some("0.1.0".into()),
        dependencies: vec![PluginDependency { plugin_id: "dep".into(), minimum_version: "1.0.0".into() }],
        capabilities: vec!["STORAGE".into()],
    };
    let j = serde_json::to_string(&m).unwrap();
    let back: PluginManifest = serde_json::from_str(&j).unwrap();
    assert_eq!(back, m);
    let s = serde_json::to_string(&DeliveryStatus::Revoked).unwrap();
    assert_eq!(s, "\"revoked\"");
}
