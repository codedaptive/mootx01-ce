// codechi:test zit
use std::collections::BTreeMap;

use serde_json::json;
use serving_lib::{initialize, JsonValue, SUPPORTED_PROTOCOL_VERSIONS};

use super::support::{jv, wire, StandInHost};

#[test]
fn supported_protocol_versions_are_newest_first() {
    assert_eq!(SUPPORTED_PROTOCOL_VERSIONS, ["2025-11-25", "2025-03-26", "2024-11-05"]);
}

#[test]
fn initialize_negotiates_the_version_and_reports_the_host() {
    let host = StandInHost::plain();
    let version_rows = [
        (Some(json!({"protocolVersion": "2024-11-05"})), "2024-11-05"),
        (Some(json!({"protocolVersion": "2025-03-26"})), "2025-03-26"),
        (Some(json!({"protocolVersion": "2025-11-25"})), "2025-11-25"),
        (Some(json!({"protocolVersion": "9999-01-01"})), "2025-11-25"),
        (Some(json!({"protocolVersion": "not-a-version-at-all"})), "2025-11-25"),
        (Some(json!({"protocolVersion": 5})), "2025-11-25"),
        (Some(json!({})), "2025-11-25"),
        (Some(json!(["2024-11-05"])), "2025-11-25"),
        (None, "2025-11-25"),
    ];
    for (params, expected) in version_rows {
        let result = initialize(&host, params.clone().map(jv).as_ref());
        assert_eq!(result.as_object().unwrap()["protocolVersion"], JsonValue::String(expected.into()), "{params:?}");
    }

    let mut extended = StandInHost::plain();
    extended.extra_server_info = BTreeMap::from([
        ("name".into(), JsonValue::String("override".into())),
        ("instanceIdentifier".into(), JsonValue::String("X".into())),
    ]);
    extended.extra_capabilities = BTreeMap::from([
        ("authenticated-first-party".into(), JsonValue::Object(BTreeMap::new())),
        ("logging".into(), jv(json!({"level": "x"}))),
    ]);
    let result_rows = [
        (
            StandInHost::plain(),
            json!({"protocolVersion": "2025-11-25"}),
            r#"{"capabilities":{"logging":{},"prompts":{"listChanged":false},"resources":{"listChanged":false,"subscribe":false},"tools":{}},"protocolVersion":"2025-11-25","serverInfo":{"name":"srv","version":"1.2.3"}}"#,
        ),
        (
            extended,
            json!({"protocolVersion": "2024-11-05"}),
            r#"{"capabilities":{"authenticated-first-party":{},"logging":{"level":"x"},"prompts":{"listChanged":false},"resources":{"listChanged":false,"subscribe":false},"tools":{}},"protocolVersion":"2024-11-05","serverInfo":{"instanceIdentifier":"X","name":"override","version":"1.2.3"}}"#,
        ),
    ];
    for (host, params, expected) in result_rows {
        assert_eq!(wire(initialize(&host, Some(&jv(params)))), expected);
    }
}
