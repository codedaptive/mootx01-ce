// codechi:test rit
//! The cognition directories, the `moot_list_lenses` envelope text and its
//! output schema.

use std::sync::Arc;

use crate::dispatch_support::{v2_dispatcher, MonitoringProbe};

use super::contradictions_support::call;
use super::support::assert_conforms;

#[test]
fn v2_cognition_directories_advertise_only_selected_handlers_and_typed_recipes() {
    let dispatcher = v2_dispatcher(Arc::new(MonitoringProbe::enabled()));

    let lenses = call(&dispatcher, "moot_list_lenses", serde_json::json!({"verbose": true}));
    assert_eq!(lenses["result"]["isError"], false, "{lenses}");
    assert_eq!(lenses["result"]["structuredContent"]["meta"]["effect"], "read");
    let names: Vec<&str> = lenses["result"]["structuredContent"]["data"]["tools"]
        .as_array().expect("typed cognition tools")
        .iter()
        .map(|tool| tool["name"].as_str().expect("tool name"))
        .collect();
    // moot_list_lenses emits alphabetically by operation name. The service
    // sorts explicitly so the contract holds regardless of registry container
    // order.
    assert_eq!(names, [
        "moot_dream", "moot_hunt_contradictions",
        "moot_lens_anticipate", "moot_lens_apriori", "moot_lens_associations",
        "moot_lens_bias", "moot_lens_cohesion", "moot_lens_complexity",
        "moot_lens_concepts", "moot_lens_constellation", "moot_lens_contradiction",
        "moot_lens_divergence", "moot_lens_drift", "moot_lens_free_association",
        "moot_lens_keystones", "moot_lens_latent_themes", "moot_lens_moment",
        "moot_lens_node_motion", "moot_lens_overlap", "moot_lens_partial_cue",
        "moot_lens_precedence", "moot_lens_rhythm", "moot_lens_successors",
        "moot_lens_theme_weather", "moot_lens_trust_synthesis",
        "moot_list_lenses", "moot_list_recipes",
        "moot_recall_composed", "moot_recall_connected", "moot_recall_distilled", "moot_recall_precise",
        "moot_recall_scoped", "moot_recall_shaped", "moot_recall_temporal", "moot_recall_vague", "moot_recall_walk",
        "moot_synthesize",
    ]);
    assert!(lenses["result"]["structuredContent"]["data"]["tools"]
        .as_array().expect("typed cognition tools")
        .iter().all(|tool| tool["input_schema"].is_object()));

    let keystones = call(&dispatcher, "moot_lens_keystones", serde_json::json!({"wing":"work"}));
    assert_eq!(keystones["result"]["isError"], false, "{keystones}");
    assert!(keystones["result"]["structuredContent"]["data"]["keystones"].is_array());

    let weather = call(&dispatcher, "moot_lens_theme_weather", serde_json::json!({}));
    assert_eq!(weather["result"]["isError"], false, "{weather}");
    assert!(weather["result"]["structuredContent"]["data"]["weather"].is_array());

    let synthesis = call(&dispatcher, "moot_synthesize", serde_json::json!({"query":"typed synthesis"}));
    assert_eq!(synthesis["result"]["isError"], false, "{synthesis}");
    assert!(synthesis["result"]["structuredContent"]["data"]["summary"].is_string());
    assert!(synthesis["result"]["structuredContent"]["data"]["results"].is_array());

    // verbose:true to fetch the full row including required_capabilities.
    // The terse default omits it.
    let recipes = call(&dispatcher, "moot_list_recipes", serde_json::json!({"verbose": true}));
    assert_eq!(recipes["result"]["isError"], false, "{recipes}");
    let recipe = recipes["result"]["structuredContent"]["data"]["recipes"]
        .as_array().expect("typed recipe records")
        .iter()
        .find(|recipe| recipe["name"] == "grounded_synthesis")
        .expect("CognitionKit recipe catalog entry");
    assert!(recipe["version"].is_string());
    assert!(recipe["description"].is_string());
    assert!(recipe["required_capabilities"].is_array());

    let invalid = call(&dispatcher, "moot_list_lenses", serde_json::json!({"verbose": "full"}));
    assert_eq!(invalid["error"]["code"], -32602);
    assert_eq!(invalid["error"]["data"]["code"], "invalid_argument");

    let unavailable = call(&dispatcher, "moot_list_recipes", serde_json::json!({
        "estate_id": "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa"
    }));
    assert_eq!(unavailable["result"]["structuredContent"]["error"]["code"], "estate_unavailable");
}

// ---------------------------------------------------------------------------
// v2-path envelope text for moot_list_lenses — through execute_cognition_catalog
// ---------------------------------------------------------------------------

/// Asserts the v2 envelope text for `moot_list_lenses` in terse and verbose
/// modes through the live v2 dispatch path (`execute_cognition_catalog`),
/// the only dispatch route the crate ships.
#[test]
fn v2_list_lenses_envelope_text_through_v2_path() {
    let dispatcher = v2_dispatcher(Arc::new(MonitoringProbe::enabled()));

    // Terse: "Listed N callable cognition tools." with a hint line appended.
    let terse = call(&dispatcher, "moot_list_lenses", serde_json::json!({}));
    assert_eq!(terse["result"]["isError"], false, "terse lenses must not error");
    let terse_text = terse["result"]["content"][0]["text"]
        .as_str()
        .expect("terse response must carry a text block");
    assert!(
        terse_text.contains("callable cognition tools."),
        "terse text must contain 'callable cognition tools.'; got: {terse_text:?}"
    );
    assert!(
        terse_text.contains("(terse — pass verbose:true"),
        "terse text must carry the schema hint; got: {terse_text:?}"
    );
    // Terse must NOT carry the full schema names list.
    assert!(
        !terse_text.contains("(full schema)"),
        "terse text must not mention 'full schema'; got: {terse_text:?}"
    );

    // Verbose: "Listed N callable cognition tools (full schema). Tools: name1, name2, …"
    let verbose = call(&dispatcher, "moot_list_lenses", serde_json::json!({"verbose": true}));
    assert_eq!(verbose["result"]["isError"], false, "verbose lenses must not error");
    let verbose_text = verbose["result"]["content"][0]["text"]
        .as_str()
        .expect("verbose response must carry a text block");
    assert!(
        verbose_text.contains("callable cognition tools (full schema). Tools:"),
        "verbose text must contain 'callable cognition tools (full schema). Tools:'; got: {verbose_text:?}"
    );
    // Verbose must NOT carry the hint.
    assert!(
        !verbose_text.contains("(terse — pass verbose:true"),
        "verbose text must not carry the terse hint; got: {verbose_text:?}"
    );
}

// ---------------------------------------------------------------------------
// outputSchema-conformance gate for moot_list_lenses — registry-based
// ---------------------------------------------------------------------------

/// Validates a LIVE `moot_list_lenses` response against the `outputSchema`
/// that the operation itself advertises in the selected registry, in both
/// terse and verbose modes.
///
/// The schema is taken from the registry (not hard-coded) so the test tracks
/// the contract instead of duplicating it.
///
/// What this catches: terse rows must carry every key the schema declares
/// `required` (`description`, `name`), and verbose rows must emit only declared
/// properties (all four are declared), since additionalProperties is false.
#[test]
fn cognition_catalog_output_schema_conforms_to_registry() {
    use aria_mcp::v2::catalog::selected_registry;

    let registry = selected_registry();
    let op = registry.operation("moot_list_lenses")
        .expect("moot_list_lenses must be in the selected registry");
    let output_schema = &op.projection.output_schema;

    let dispatcher = v2_dispatcher(Arc::new(MonitoringProbe::enabled()));

    // The declared outputSchema describes the whole structuredContent envelope
    // (surface_version, tool, data, meta, and the optional hint), not the data
    // payload alone, so the envelope is what gets validated against it.
    let terse = call(&dispatcher, "moot_list_lenses", serde_json::json!({}));
    assert_eq!(terse["result"]["isError"], false, "terse lenses must not error");
    assert_conforms(&terse["result"]["structuredContent"], output_schema, "terse");

    let verbose = call(&dispatcher, "moot_list_lenses", serde_json::json!({"verbose": true}));
    assert_eq!(verbose["result"]["isError"], false, "verbose lenses must not error");
    assert_conforms(&verbose["result"]["structuredContent"], output_schema, "verbose");
}
