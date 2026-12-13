use dc_types::{ClientIdentity, SuperProperties};
use serde_json::Value;

#[test]
fn properties_serialize_in_protocol_order_with_optional_fields_omitted() {
    let mut properties = SuperProperties::new(&ClientIdentity::default());
    properties.window_manager = None;
    properties.distro = None;
    properties.runtime_environment = None;
    properties.display_server = None;
    let encoded = serde_json::to_string(&properties).unwrap();
    // serde_json's default map does not retain order; the serialized bytes do.
    let expected = [
        "os",
        "browser",
        "release_channel",
        "client_version",
        "os_version",
        "os_version_is_release",
        "os_sdk_version",
        "os_arch",
        "app_arch",
        "system_locale",
        "has_client_mods",
        "design_id",
        "client_launch_id",
        "browser_user_agent",
        "browser_version",
        "window_manager",
        "distro",
        "runtime_environment",
        "display_server",
        "os_build_revision",
        "client_build_number",
        "native_build_number",
        "client_event_source",
        "launch_signature",
        "client_heartbeat_session_id",
        "client_app_state",
    ];
    let positions: Vec<_> = expected
        .iter()
        .filter_map(|key| encoded.find(&format!("\"{key}\":")))
        .collect();
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
    let value: Value = serde_json::from_str(&encoded).unwrap();
    assert_eq!(value["browser"], "Discord Client");
    assert_eq!(value["design_id"], 4);
    for key in [
        "window_manager",
        "distro",
        "display_server",
        "os_sdk_version",
    ] {
        assert!(value.get(key).is_none(), "{key} should be omitted");
    }
}

#[test]
fn optional_properties_are_serialized_when_set() {
    let mut properties = SuperProperties::new(&ClientIdentity::default());
    properties.window_manager = Some("sway,wayland".into());
    properties.has_client_mods = Some(false);
    properties.client_heartbeat_session_id = Some("heartbeat-id".into());
    let value = serde_json::to_value(&properties).unwrap();
    assert_eq!(value["window_manager"], "sway,wayland");
    assert_eq!(value["has_client_mods"], false);
    assert_eq!(value["client_heartbeat_session_id"], "heartbeat-id");
}

#[test]
fn runtime_defaults_use_configurable_release_and_linux_facts() {
    let identity = ClientIdentity {
        client_version: "1.2.3".into(),
        client_build_number: 42,
        release_channel: "canary".into(),
        ..Default::default()
    };
    let value = serde_json::to_value(SuperProperties::new(&identity)).unwrap();
    assert_eq!(value["os"], "linux");
    assert_eq!(value["release_channel"], "canary");
    assert_eq!(value["client_version"], "1.2.3");
    assert_eq!(value["client_build_number"], 42);
    assert_eq!(value["os_arch"], std::env::consts::ARCH);
    assert_eq!(value["app_arch"], std::env::consts::ARCH);
    let user_agent = value["browser_user_agent"].as_str().unwrap();
    assert!(user_agent.starts_with(&format!(
        "Mozilla/5.0 (X11; Linux {}) AppleWebKit/537.36 (KHTML, like Gecko) discord/1.2.3 Chrome/",
        std::env::consts::ARCH
    )));
    assert!(user_agent.ends_with(" Safari/537.36"));
    let (_, chrome_and_electron) = user_agent.split_once("Chrome/").expect("Chrome segment");
    let (chrome_version, _) = chrome_and_electron
        .split_once(" Electron/")
        .expect("Electron segment");
    assert_eq!(chrome_version, "152.0.7977.169");
    let (_, electron_version) = user_agent
        .split_once(" Electron/")
        .expect("Electron segment");
    assert_eq!(electron_version, "44.12.0 Safari/537.36");
    assert_eq!(value["runtime_environment"], "native");
    // Phoenix always fills these, falling back to "unknown" literals.
    assert!(
        value["window_manager"]
            .as_str()
            .is_some_and(|v| v.contains(','))
    );
    assert!(value["display_server"].as_str().is_some());
    let locale = value["system_locale"].as_str().unwrap();
    assert!(!locale.contains(['_', '.', '@']), "{locale} is not BCP 47");
}

#[test]
fn default_identity_reuses_process_launch_ids() {
    let first = ClientIdentity::default();
    let second = ClientIdentity::default();
    assert_eq!(first.client_launch_id, second.client_launch_id);
    assert_eq!(first.launch_signature, second.launch_signature);
}
