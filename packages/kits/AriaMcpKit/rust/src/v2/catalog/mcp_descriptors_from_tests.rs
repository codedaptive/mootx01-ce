// codechi:test zit
use std::collections::BTreeSet;

use serde_json::json;

use crate::v2::operation::{V2OperationEffect, V2ToolAnnotations};

use super::mcp_descriptors_from::mcp_descriptors_from;

fn operation(name: &str, requires: &[&str], lens_lane_order: Option<u64>, hints: (bool, bool, bool)) -> serde_json::Value {
    let mut operation = json!({
        "identity": format!("{name}_identity"),
        "name": name,
        "effect": if hints.0 { "read" } else { "write" },
        "description": format!("{name} description"),
        "intents": [format!("{name} intent")],
        "example": null,
        "input_schema": {"type": "object"},
        "output_schema": {"type": "object", "title": name},
        "provenance": "interface",
        "requires": requires,
        "read_only": hints.0,
        "destructive": hints.1,
        "open_world": hints.2,
    });
    if let Some(order) = lens_lane_order {
        operation["lens_lane_order"] = json!(order);
    }
    operation
}

#[test]
fn mcp_descriptors_from_maps_each_generated_operation() {
    let rows = [
        ("base_read", operation("base_read", &[], None, (true, false, false)), ["core"].as_slice(), false, (true, false, false), V2OperationEffect::Read),
        ("vault_write", operation("vault_write", &["vault"], None, (false, true, true)), ["vault"].as_slice(), false, (false, true, true), V2OperationEffect::Write),
        ("lens_read", operation("lens_read", &[], Some(3), (true, false, false)), ["core"].as_slice(), true, (true, false, false), V2OperationEffect::Read),
        ("additive_write", operation("additive_write", &[], None, (false, false, false)), ["core"].as_slice(), false, (false, false, false), V2OperationEffect::Write),
    ];
    for (name, source, features, lens, (read_only, destructive, open_world), effect) in rows {
        let descriptors = mcp_descriptors_from(&json!({"operations": [source]}).to_string()).unwrap();
        assert_eq!(descriptors.len(), 1, "{name}");
        let descriptor = &descriptors[0];
        assert_eq!(descriptor.identity, format!("{name}_identity"), "{name}");
        assert_eq!(descriptor.public_name, name, "{name}");
        assert_eq!(descriptor.effect, effect, "{name}");
        assert_eq!(
            descriptor.availability.required_features,
            features.iter().map(|feature| (*feature).to_owned()).collect::<BTreeSet<_>>(),
            "{name}"
        );
        assert!(descriptor.availability.required_lanes.is_empty(), "{name}");
        assert!(descriptor.availability.required_capabilities.is_empty(), "{name}");
        assert_eq!(descriptor.lens_lane_member, lens, "{name}");
        assert_eq!(descriptor.annotations, V2ToolAnnotations { read_only, destructive, open_world }, "{name}");
        assert_eq!(descriptor.help.description, format!("{name} description"), "{name}");
        assert_eq!(descriptor.help.intents, vec![format!("{name} intent")], "{name}");
        assert_eq!(descriptor.help.example, None, "{name}");
        assert_eq!(descriptor.input_schema, json!({"type": "object"}), "{name}");
        assert_eq!(descriptor.projection.output_schema, json!({"type": "object", "title": name}), "{name}");
        assert!(descriptor.projection.compact_text, "{name}");
        assert!(descriptor.recipe_bindings.is_empty(), "{name}");
    }
    let mut unknown = operation("unknown_field", &[], None, (true, false, false));
    unknown["lanes"] = json!(["mcp"]);
    assert!(mcp_descriptors_from(&json!({"operations": [unknown]}).to_string()).is_err());
}
