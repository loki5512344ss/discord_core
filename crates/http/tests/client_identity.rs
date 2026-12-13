use dc_http::RemoteClientInfo;
use dc_types::{ClientIdentity, SuperProperties};

#[test]
fn remote_info_updates_release_properties_and_preserves_local_identity() {
    let identity = ClientIdentity {
        release_channel: "canary".into(),
        client_version: "1.2.3".into(),
        client_build_number: 42,
        native_build_number: Some(17),
        client_launch_id: "launch-id".into(),
        launch_signature: "launch-signature".into(),
    };
    let info = RemoteClientInfo {
        build_number: 693686,
        version_hash: Some("abc123".into()),
        release_channel: Some("stable".into()),
    };

    let updated = identity.clone().with_remote_info(&info);

    assert_eq!(
        updated,
        ClientIdentity {
            client_build_number: 693686,
            release_channel: "stable".into(),
            ..identity
        }
    );
    let properties = serde_json::to_value(SuperProperties::new(&updated)).unwrap();
    assert_eq!(properties["client_build_number"], 693686);
    assert_eq!(properties["release_channel"], "stable");
    assert_eq!(properties["client_version"], "1.2.3");
}

#[test]
fn remote_info_without_optional_fields_preserves_release_channel() {
    let identity = ClientIdentity {
        release_channel: "canary".into(),
        client_build_number: 42,
        ..Default::default()
    };
    let info = RemoteClientInfo {
        build_number: 693686,
        version_hash: None,
        release_channel: None,
    };

    assert_eq!(
        identity.clone().with_remote_info(&info),
        ClientIdentity {
            client_build_number: 693686,
            ..identity
        }
    );
}
