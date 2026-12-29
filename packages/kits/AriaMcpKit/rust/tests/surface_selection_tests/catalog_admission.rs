// codechi:test rit
//! The selected catalog and admission agree on the ready subset, with the shared
//! mission02 vectors as the expected schemas.

use std::sync::{atomic::Ordering, Arc};
use std::{fs, path::Path};

use aria_mcp::v2::catalog::{selected_capability_digest, selected_registry_with_vault};

use crate::dispatch_support::{tool_list, v2_dispatcher, MonitoringProbe};

use super::contradictions_support::call;

fn mission02_catalog_operation(name: &str) -> serde_json::Value {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
        .expect("CARGO_MANIFEST_DIR must be set during cargo test");
    let fixture_path = Path::new(&manifest_dir)
        .parent()
        .expect("rust manifest must sit beneath AriaMcpKit")
        .join("Tests/Conformance/aria_v2_mission02_vectors.json");
    let raw = fs::read_to_string(&fixture_path)
        .unwrap_or_else(|error| panic!("read shared ARIA v2 vectors at {}: {error}", fixture_path.display()));
    let fixture: serde_json::Value = serde_json::from_str(&raw)
        .expect("shared ARIA v2 mission02 vectors must be valid JSON");
    let mut operation = fixture["catalog"]["operations"]
        .as_array()
        .expect("mission02 catalog operations")
        .iter()
        .find(|operation| operation["name"] == name)
        .unwrap_or_else(|| panic!("mission02 catalog missing {name}"))
        .clone();
    if name.starts_with("moot_lens_") || name.starts_with("moot_recall_") {
        let schema_path = Path::new(&manifest_dir)
            .parent()
            .expect("rust manifest must sit beneath AriaMcpKit")
            .join("Tests/Conformance/aria_v2_output_schemas_recall_lens.json");
        let schemas: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(&schema_path).unwrap_or_else(|error| {
                panic!("read lens output schemas at {}: {error}", schema_path.display())
            }),
        ).expect("shared lens output schemas must be valid JSON");
        operation["outputSchema"]["properties"]["data"] = resolve_local_schema_refs(
            schemas["operations"][name]["data_schema"].clone(),
            &schemas["$defs"],
        );
    } else if name == "moot_synthesize"
        || matches!(name, "moot_reindex" | "moot_reclassify_fdc" | "moot_palace_import" | "moot_json_import") {
        let schema_path = Path::new(&manifest_dir)
            .parent()
            .expect("rust manifest must sit beneath AriaMcpKit")
            .join("Tests/Conformance/aria_v2_output_schemas_core.json");
        let schemas: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(&schema_path).unwrap_or_else(|error| {
                panic!("read core output schemas at {}: {error}", schema_path.display())
            }),
        ).expect("shared core output schemas must be valid JSON");
        operation["outputSchema"]["properties"]["data"] = resolve_local_schema_refs(
            schemas["operations"][name]["data_schema"].clone(),
            &schemas["definitions"],
        );
    } else if matches!(name,
        "moot_file_dataset" | "moot_dataset_query" | "moot_dataset_stats"
        | "moot_vault_status" | "moot_vault_reconcile"
    ) {
        let schema_path = Path::new(&manifest_dir)
            .parent()
            .expect("rust manifest must sit beneath AriaMcpKit")
            .join("Tests/Conformance/aria_v2_output_schemas_edge.json");
        let schemas: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(&schema_path).unwrap_or_else(|error| {
                panic!("read edge output schemas at {}: {error}", schema_path.display())
            }),
        ).expect("shared edge output schemas must be valid JSON");
        operation["outputSchema"]["properties"]["data"] = resolve_local_schema_refs(
            schemas["operations"][name]["data_schema"].clone(),
            &serde_json::Value::Null,
        );
    }
    operation
}

fn resolve_local_schema_refs(
    value: serde_json::Value,
    definitions: &serde_json::Value,
) -> serde_json::Value {
    match value {
        serde_json::Value::Object(mut object) => {
            if let Some(reference) = object.get("$ref").and_then(serde_json::Value::as_str) {
                if let Some(name) = reference.strip_prefix("#/definitions/")
                    .or_else(|| reference.strip_prefix("#/$defs/"))
                {
                    return resolve_local_schema_refs(definitions[name].clone(), definitions);
                }
            }
            for child in object.values_mut() {
                *child = resolve_local_schema_refs(std::mem::take(child), definitions);
            }
            serde_json::Value::Object(object)
        }
        serde_json::Value::Array(values) => serde_json::Value::Array(
            values.into_iter().map(|value| resolve_local_schema_refs(value, definitions)).collect(),
        ),
        value => value,
    }
}

#[test]
fn v2_catalog_and_admission_are_the_same_ready_subset() {
    let probe = Arc::new(MonitoringProbe::enabled());
    let dispatcher = v2_dispatcher(Arc::clone(&probe));
    let list = tool_list(&dispatcher);
    let tools = list["result"]["tools"].as_array().expect("tools list");
    assert_eq!(tools.len(), 93, "selected callable roster count");
    assert!(tools.iter().all(|tool| tool.get("annotations").is_some()));
    let annotations = |name: &str| {
        tools.iter().find(|tool| tool["name"] == name)
            .unwrap_or_else(|| panic!("missing selected tool {name}"))["annotations"].clone()
    };
    assert_eq!(annotations("moot_memory_get"), serde_json::json!({
        "readOnlyHint":true,"destructiveHint":false,"openWorldHint":false
    }));
    assert_eq!(annotations("moot_file_memory"), serde_json::json!({
        "readOnlyHint":false,"destructiveHint":false,"openWorldHint":false
    }));
    assert_eq!(annotations("moot_erase_memory"), serde_json::json!({
        "readOnlyHint":false,"destructiveHint":true,"openWorldHint":false
    }));
    assert_eq!(annotations("moot_vault_export"), serde_json::json!({
        "readOnlyHint":false,"destructiveHint":true,"openWorldHint":true
    }));
    assert_eq!(tools.iter().map(|tool| tool["name"].as_str().unwrap()).collect::<Vec<_>>(), vec![
        "moot_confirm_memory", "moot_connection_map", "moot_connection_proposals", "moot_connection_search", "moot_dataset_query", "moot_dataset_stats", "moot_drain_status", "moot_dream", "moot_erase_memory", "moot_estate_map", "moot_estate_ping", "moot_estate_status",
        "moot_fact_quality_level_set", "moot_fact_quality_level_status",
        "moot_fact_search", "moot_fact_timeline", "moot_federated_recall", "moot_file_dataset", "moot_file_fact", "moot_file_memory", "moot_help", "moot_hunt_contradictions", "moot_jev_judge_set", "moot_jev_judge_status", "moot_json_import", "moot_lens_anticipate", "moot_lens_apriori", "moot_lens_associations", "moot_lens_bias", "moot_lens_cohesion", "moot_lens_complexity", "moot_lens_concepts", "moot_lens_constellation", "moot_lens_contradiction", "moot_lens_divergence", "moot_lens_drift", "moot_lens_free_association", "moot_lens_keystones", "moot_lens_latent_themes", "moot_lens_moment", "moot_lens_node_motion", "moot_lens_overlap", "moot_lens_partial_cue", "moot_lens_precedence", "moot_lens_rhythm", "moot_lens_successors", "moot_lens_theme_weather", "moot_lens_trust_synthesis", "moot_link_memories", "moot_list_lenses", "moot_list_recipes",
        "moot_memory_get", "moot_memory_list", "moot_memory_recall_transcript", "moot_memory_search", "moot_migration_confirm", "moot_migration_run", "moot_monitoring_set",
        "moot_monitoring_status", "moot_move_memory", "moot_palace_import", "moot_propose_contradictions",
        "moot_read_journal", "moot_rebuild_status", "moot_recall_candidate_pick_set", "moot_recall_candidate_pick_status", "moot_recall_composed", "moot_recall_connected", "moot_recall_distilled", "moot_recall_effort_set", "moot_recall_effort_status", "moot_recall_precise", "moot_recall_scoped", "moot_recall_shaped", "moot_recall_similar", "moot_recall_temporal", "moot_recall_vague", "moot_recall_walk", "moot_reclassify_fdc", "moot_reindex", "moot_retire_fact", "moot_review_fact", "moot_review_tunnel", "moot_synthesize", "moot_timing_report", "moot_update_memory", "moot_vault_export", "moot_vault_import", "moot_vault_job", "moot_vault_reconcile", "moot_vault_status", "moot_withdraw_memory", "moot_write_journal",
    ]);
    // Build the registry once to read effect; tools/list does not emit effect.
    // Vault defaults on (absent MOOTX01_VAULT env var = on), so pass true to
    // match the dispatcher's catalog and include vault-gated operations.
    let registry = selected_registry_with_vault(true);
    for name in [
        "moot_reindex", "moot_reclassify_fdc", "moot_palace_import", "moot_json_import",
        "moot_file_dataset", "moot_dataset_query", "moot_dataset_stats", "moot_vault_export", "moot_vault_import",
        "moot_vault_status", "moot_vault_reconcile", "moot_vault_job",
        "moot_recall_precise", "moot_recall_temporal", "moot_recall_connected", "moot_recall_scoped",
        "moot_recall_composed", "moot_recall_shaped", "moot_recall_distilled", "moot_recall_vague", "moot_recall_walk",
        "moot_lens_keystones", "moot_lens_constellation", "moot_lens_free_association",
        "moot_lens_bias", "moot_lens_cohesion", "moot_lens_contradiction", "moot_lens_theme_weather",
        "moot_lens_latent_themes", "moot_lens_drift", "moot_lens_trust_synthesis",
        "moot_lens_partial_cue", "moot_lens_anticipate", "moot_lens_node_motion",
        "moot_lens_successors", "moot_lens_overlap", "moot_lens_divergence",
        "moot_lens_associations", "moot_lens_concepts", "moot_lens_apriori",
        "moot_lens_moment", "moot_lens_rhythm", "moot_lens_precedence",
        "moot_lens_complexity", "moot_synthesize", "moot_dream",
    ] {
        let expected = mission02_catalog_operation(name);
        let actual = tools.iter().find(|tool| tool["name"] == name)
            .unwrap_or_else(|| panic!("selected catalog missing {name}"));
        assert_eq!(actual["inputSchema"], expected["inputSchema"], "{name} input schema");
        assert_eq!(actual["outputSchema"], expected["outputSchema"], "{name} output schema");
        assert_eq!(actual["description"], expected["description"], "{name} description");
        let descriptor = registry.operation(name)
            .unwrap_or_else(|| panic!("registry missing {name}"));
        assert_eq!(
            serde_json::to_value(descriptor.effect).unwrap(),
            expected["effect"],
            "{name} effect"
        );
    }
    // inputSchema-only loop. This loop and the strict loop above stay as an
    // independent check against the hand-written typed schemas in the side
    // fixtures (aria_v2_output_schemas_*.json);
    // fixture_snapshot_gates_every_operation gates all 93 operations verbatim
    // against the fixture without side-fixture patching.
    // moot_file_dataset is also gated in the strict loop above; its inputSchema
    // check here is redundant but kept for explicitness.
    for name in [
        "moot_memory_get", "moot_memory_search", "moot_link_memories",
        "moot_review_tunnel", "moot_file_dataset",
    ] {
        let expected = mission02_catalog_operation(name);
        let actual = tools.iter().find(|tool| tool["name"] == name)
            .unwrap_or_else(|| panic!("selected catalog missing {name}"));
        assert_eq!(actual["inputSchema"], expected["inputSchema"], "{name} input schema");
        assert_eq!(actual["description"], expected["description"], "{name} description");
        let descriptor = registry.operation(name)
            .unwrap_or_else(|| panic!("registry missing {name}"));
        assert_eq!(
            serde_json::to_value(descriptor.effect).unwrap(),
            expected["effect"],
            "{name} effect"
        );
    }

    let response = call(&dispatcher, "moot_monitoring_status", serde_json::json!({}));
    assert_eq!(response["result"]["isError"], false);
    assert_eq!(
        response["result"]["structuredContent"],
        serde_json::json!({
            "surface_version": "v2",
            "tool": "moot_monitoring_status",
            "data": { "monitoring": "enabled" },
            "meta": {
                "build_id": "test-serial",
                "capability_digest": selected_capability_digest(),
                "completeness": "incomplete",
                "effect": "read"
            }
        })
    );
    assert_eq!(probe.reads.load(Ordering::SeqCst), 1);
    assert_eq!(probe.writes.load(Ordering::SeqCst), 0);

    let concepts = call(&dispatcher, "moot_lens_concepts", serde_json::json!({}));
    assert_eq!(concepts["result"]["isError"], false, "{concepts}");
    assert!(concepts["result"]["structuredContent"]["data"]["concepts"].is_array());
    assert!(concepts["result"]["structuredContent"]["data"]["coverDeltas"].is_array());
}
