use super::{
    AddonKind, AddonManifest, AddonProtocol, ProcessRequest, ProcessResponse, ADDON_SCHEMA,
};

fn sample(protocol: AddonProtocol, entrypoint: Option<&str>) -> AddonManifest {
    AddonManifest {
        schema: ADDON_SCHEMA,
        id: "sample".to_string(),
        name: "Sample".to_string(),
        version: "1.2.3".to_string(),
        kind: AddonKind::Plugin,
        protocol,
        entrypoint: entrypoint.map(str::to_string),
        description: Some("sample addon".to_string()),
        capabilities: vec!["read-system".to_string()],
    }
}

#[test]
fn manifest_serde_round_trip() {
    let manifest = sample(AddonProtocol::ProcessJsonV1, Some("bin/sample"));
    let json = serde_json::to_string(&manifest).unwrap();
    assert!(json.contains("\"kind\":\"plugin\""));
    assert!(json.contains("\"protocol\":\"process_json_v1\""));
    let decoded: AddonManifest = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, manifest);
}

#[test]
fn manifest_serde_defaults_optional_fields() {
    let json =
        r#"{"id":"clock","name":"Clock","version":"0.1.0","kind":"theme","protocol":"data_v1"}"#;
    let manifest: AddonManifest = serde_json::from_str(json).unwrap();
    assert_eq!(manifest.schema, ADDON_SCHEMA);
    assert_eq!(manifest.entrypoint, None);
    assert_eq!(manifest.description, None);
    assert!(manifest.capabilities.is_empty());
    assert!(manifest.validate().is_ok());
}

#[test]
fn kind_dir_names_are_singular() {
    let kinds = [
        (AddonKind::Plugin, "plugin"),
        (AddonKind::Effect, "effect"),
        (AddonKind::Widget, "widget"),
        (AddonKind::Layout, "layout"),
        (AddonKind::Theme, "theme"),
        (AddonKind::Extension, "extension"),
    ];
    for (kind, dir) in kinds {
        assert_eq!(kind.dir_name(), dir);
        assert_eq!(kind.as_str(), dir);
        assert_eq!(serde_json::to_string(&kind).unwrap(), format!("\"{dir}\""));
    }
}

#[test]
fn protocol_wire_values_are_snake_case() {
    let protocols = [
        (AddonProtocol::ProcessJsonV1, "process_json_v1"),
        (AddonProtocol::DataV1, "data_v1"),
        (AddonProtocol::WasmV1, "wasm_v1"),
    ];
    for (protocol, wire) in protocols {
        assert_eq!(protocol.as_str(), wire);
        assert_eq!(
            serde_json::to_string(&protocol).unwrap(),
            format!("\"{wire}\"")
        );
        assert_eq!(
            serde_json::from_str::<AddonProtocol>(&format!("\"{wire}\"")).unwrap(),
            protocol
        );
    }
}

#[test]
fn validate_accepts_executable_and_data_addons() {
    assert!(sample(AddonProtocol::ProcessJsonV1, Some("bin/sample"))
        .validate()
        .is_ok());
    assert!(sample(AddonProtocol::WasmV1, Some("sample.wasm"))
        .validate()
        .is_ok());
    assert!(sample(AddonProtocol::DataV1, None).validate().is_ok());
}

#[test]
fn validate_rejects_bad_schema_and_empty_fields() {
    let mut manifest = sample(AddonProtocol::ProcessJsonV1, Some("bin/sample"));
    manifest.schema = ADDON_SCHEMA + 1;
    assert!(manifest.validate().unwrap_err().contains("schema"));

    let mut manifest = sample(AddonProtocol::ProcessJsonV1, Some("bin/sample"));
    manifest.id = "  ".to_string();
    assert!(manifest.validate().unwrap_err().contains("id"));

    let mut manifest = sample(AddonProtocol::ProcessJsonV1, Some("bin/sample"));
    manifest.name.clear();
    assert!(manifest.validate().unwrap_err().contains("name"));

    let mut manifest = sample(AddonProtocol::ProcessJsonV1, Some("bin/sample"));
    manifest.version.clear();
    assert!(manifest.validate().unwrap_err().contains("version"));
}

#[test]
fn validate_checks_entrypoint_per_protocol() {
    for protocol in [AddonProtocol::ProcessJsonV1, AddonProtocol::WasmV1] {
        let err = sample(protocol, None).validate().unwrap_err();
        assert!(err.contains("entrypoint"));
        let err = sample(protocol, Some("   ")).validate().unwrap_err();
        assert!(err.contains("entrypoint"));
    }
    let err = sample(AddonProtocol::DataV1, Some("data.json"))
        .validate()
        .unwrap_err();
    assert!(err.contains("entrypoint"));
}

#[test]
fn process_messages_use_line_delimited_json_fields() {
    let request = ProcessRequest::execute(7, serde_json::json!({"action": "refresh"}));
    assert_eq!(
        serde_json::to_string(&request).unwrap(),
        r#"{"id":7,"method":"execute","params":{"action":"refresh"}}"#
    );
    let decoded: ProcessRequest =
        serde_json::from_str(&serde_json::to_string(&request).unwrap()).unwrap();
    assert_eq!(decoded, request);
    assert_eq!(ProcessRequest::tick(1).method, "tick");
    assert_eq!(ProcessRequest::shutdown(2).method, "shutdown");

    let response = ProcessResponse::ok(7, serde_json::json!({"ok": true}));
    assert_eq!(
        serde_json::to_string(&response).unwrap(),
        r#"{"id":7,"result":{"ok":true},"error":null}"#
    );
    assert!(!response.is_error());

    let error = ProcessResponse::error(8, "boom");
    assert!(error.is_error());
    assert_eq!(error.result, None);
    assert_eq!(error.error.as_deref(), Some("boom"));
}
