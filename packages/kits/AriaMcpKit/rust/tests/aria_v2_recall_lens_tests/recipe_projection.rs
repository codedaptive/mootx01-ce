// codechi:test zit
//! The recipe recall projection: no legacy payload fields, and capabilities
//! nested in the Swift canonical shape.

use aria_mcp::v2::recall_lens::*;

use super::support::MEMORY;

#[test]
fn direct_recipe_projection_has_no_legacy_rendered_payload_field() {
    let projection = V2RecipeRecallData {
        results: vec![serde_json::json!({"id": MEMORY, "retrievalSource": "walk"})],
        metadata: Some(
            serde_json::json!({"walk": {"stage": "stage1_session_hybrid", "stoppedEarly": true}}),
        ),
    };
    let value = serde_json::to_value(projection).unwrap();
    assert!(value["results"].is_array());
    assert_eq!(value["capabilities"]["walk"]["stoppedEarly"], true);
    assert!(value.get("metadata").is_none());
    assert!(value.get("text").is_none());
    assert!(value.get("content").is_none());
}

#[test]
fn recipe_projection_uses_swift_canonical_temporal_capability_shape() {
    let projection = V2RecipeRecallData {
        results: vec![serde_json::json!({"id": MEMORY, "eventTime": "2026-03-15T10:00:00Z"})],
        metadata: Some(serde_json::json!({"temporal": {
            "mode": "tight", "source": "explicit", "grab": "dated",
            "from": "2026-03-01T00:00:00Z", "to": "2026-03-31T23:59:59Z", "widenedDays": 2
        }})),
    };
    let value = serde_json::to_value(projection).unwrap();
    assert_eq!(value["capabilities"]["temporal"]["source"], "explicit");
    assert_eq!(value["capabilities"]["temporal"]["widenedDays"], 2);
    assert!(value["results"][0].get("inWindow").is_none());
    assert!(value["results"][0].get("padDays").is_none());
}

#[test]
fn recipe_projection_nests_discrimination_under_capabilities() {
    let value = serde_json::to_value(V2RecipeRecallData {
        results: vec![],
        metadata: Some(serde_json::json!({"discrimination": "medium"})),
    })
    .unwrap();
    assert_eq!(value["capabilities"]["discrimination"], "medium");
    assert!(value.get("metadata").is_none());
}
