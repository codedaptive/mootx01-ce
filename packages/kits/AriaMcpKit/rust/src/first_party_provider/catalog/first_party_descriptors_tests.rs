// codechi:test zit
use std::collections::BTreeSet;

use serde_json::json;

use crate::v2::operation::{V2OperationEffect, V2ToolAnnotations};

use super::first_party_descriptors::first_party_descriptors;
use super::FirstPartyCatalog;

fn lane(operation: serde_json::Value) -> serde_json::Value {
    json!({
        "provider_name": "Provider",
        "contract_version": "2.0.0",
        "aria_supported_version": "v9",
        "capabilities": ["b.second", "a.first"],
        "admitted_older": [
            {"contract_version": "1.1.0", "capability_digest": "d11"},
            {"contract_version": "1.0.0", "capability_digest": "d10"},
        ],
        "operations": [operation],
    })
}

fn operation(name: &str, effect: &str, requires: &[&str], hints: (bool, bool, bool)) -> serde_json::Value {
    json!({
        "identity": format!("{name}_identity"),
        "name": name,
        "effect": effect,
        "description": format!("{name} description"),
        "intents": [],
        "example": null,
        "input_schema": {"type": "object", "required": []},
        "output_schema": {"type": "object", "title": name},
        "provenance": "interface",
        "requires": requires,
        "read_only": hints.0,
        "destructive": hints.1,
        "open_world": hints.2,
    })
}

#[test]
fn first_party_descriptors_map_the_lane_operations() {
    let rows = [
        ("read_op", operation("read_op", "read", &[], (true, false, false)), V2OperationEffect::Read, (true, false, false)),
        ("write_op", operation("write_op", "write", &[], (false, true, false)), V2OperationEffect::Write, (false, true, false)),
        ("vault_op", operation("vault_op", "write", &["vault"], (false, true, true)), V2OperationEffect::Write, (false, true, true)),
    ];
    for (name, source, effect, (read_only, destructive, open_world)) in rows {
        let catalog: FirstPartyCatalog = serde_json::from_value(lane(source)).unwrap();
        assert_eq!(catalog.provider_name, "Provider");
        assert_eq!(catalog.contract_version, "2.0.0");
        assert_eq!(catalog.aria_supported_version, "v9");
        assert_eq!(catalog.capabilities, ["b.second", "a.first"]);
        assert_eq!(catalog.admitted_older[0].contract_version, "1.1.0");
        assert_eq!(catalog.admitted_older[1].capability_digest, "d10");
        let descriptors = first_party_descriptors(&catalog);
        assert_eq!(descriptors.len(), 1, "{name}");
        let descriptor = &descriptors[0];
        assert_eq!(descriptor.identity, format!("{name}_identity"), "{name}");
        assert_eq!(descriptor.public_name, name, "{name}");
        assert_eq!(descriptor.effect, effect, "{name}");
        assert_eq!(descriptor.availability.required_lanes, BTreeSet::from(["first_party".to_owned()]), "{name}");
        assert!(descriptor.availability.required_features.is_empty(), "{name}");
        assert!(descriptor.availability.required_capabilities.is_empty(), "{name}");
        assert!(!descriptor.lens_lane_member, "{name}");
        assert_eq!(descriptor.annotations, V2ToolAnnotations { read_only, destructive, open_world }, "{name}");
        assert!(descriptor.help.intents.is_empty(), "{name}");
        assert_eq!(descriptor.help.example, None, "{name}");
        assert_eq!(descriptor.input_schema, json!({"type": "object", "required": []}), "{name}");
        assert_eq!(descriptor.projection.output_schema, json!({"type": "object", "title": name}), "{name}");
    }
    let mut unknown = lane(operation("read_op", "read", &[], (true, false, false)));
    unknown["lanes"] = json!(["first_party"]);
    assert!(serde_json::from_value::<FirstPartyCatalog>(unknown).is_err());
}
