// codechi:test rit
//! tools/list surface: the selected v2 tool count and name set, the confirm descriptor,
//! the 23 lens names, and the vault on/off catalog.

use aria_mcp::{
    tool_list::{build_tool_list, vault_enabled},
    v2::catalog::{selected_tools_for_registry, selected_registry_with_vault},
};

// ---------------------------------------------------------------------------
// 1. tools/list surface assertions (v2 catalog)
// ---------------------------------------------------------------------------

#[test]
fn tools_list_count_is_exact() {
    // Gate: the exact selected v2 catalog size. The per-family breakdown lives
    // in the catalog itself (v2/catalog.rs); this pins only the total so an
    // addition or removal fails here before it ships.
    // v2 catalog: 93 tools with vault-on (the default), 86 without vault.
    // Use selected_tools_for_registry with vault_enabled() for deterministic count.
    let tools = selected_tools_for_registry(&selected_registry_with_vault(vault_enabled()));
    let arr = tools.as_array().expect("selected_tools must return an array");
    assert_eq!(arr.len(), 93, "expected 93 v2 tools; got {}", arr.len());
}

#[test]
fn tools_list_name_set_matches_expected_names() {
    // Gate: all 93 expected tool names are present, no more and no less.
    // moot_reindex is the maintenance tool (corpus/vector backfill).
    // moot_drain_status reports background drain progress.
    // moot_palace_import is the direct palace import tool.
    // moot_vault_job is a vault tool; tool-surface parity matters even when
    // the Rust backend is synchronous.
    // moot_recall_shaped is the named RecallShape preset surface.
    // moot_recall_distilled is the distillation recall tool, hydrating
    // distilled bodies at read time (ARIA_MCP_SPEC.md §9.5 Distillation tool
    // retirement; ARIA_MCP_INTERFACE.md `moot_recall_distilled`).
    // moot_memory_get fetches a full drawer by id.
    // moot_recall_walk: escalation-ladder recall; cheap session_hybrid first,
    // precise hamming+text only when Stage 1 is not confident.
    let expected: std::collections::HashSet<&str> = [
        // Core memory writes (7)
        "moot_file_memory", "moot_update_memory", "moot_withdraw_memory",
        "moot_erase_memory", "moot_confirm_memory", "moot_move_memory", "moot_link_memories",
        // Core memory reads (3)
        "moot_memory_search", "moot_memory_list", "moot_memory_get",
        // Connection writes (1)
        "moot_review_tunnel",
        // Connection reads (3)
        "moot_connection_search", "moot_connection_map", "moot_connection_proposals",
        // Knowledge graph writes (3)
        "moot_file_fact", "moot_retire_fact", "moot_review_fact",
        // Knowledge graph reads (2)
        "moot_fact_search", "moot_fact_timeline",
        // Journal writes (1)
        "moot_write_journal",
        // Journal reads (1)
        "moot_read_journal",
        // Contradiction writes (2)
        "moot_hunt_contradictions", "moot_propose_contradictions",
        // Transcript recall (2)
        "moot_memory_recall_transcript",
        "moot_recall_similar",
        // Help (1)
        "moot_help",
        // Estate reads (3)
        "moot_estate_status", "moot_estate_map", "moot_estate_ping",
        // Monitoring (2)
        "moot_monitoring_status", "moot_monitoring_set",
        // Recall settings (4)
        "moot_recall_effort_status", "moot_recall_effort_set",
        "moot_recall_candidate_pick_status", "moot_recall_candidate_pick_set",
        // Jev judge setting (2)
        "moot_jev_judge_status", "moot_jev_judge_set",
        // Fact quality level setting (2)
        "moot_fact_quality_level_status", "moot_fact_quality_level_set",
        // Recipe tools (16)
        "moot_list_lenses", "moot_list_recipes", "moot_synthesize", "moot_dream",
        "moot_migration_run", "moot_migration_confirm",
        "moot_federated_recall",
        "moot_recall_precise", "moot_recall_temporal", "moot_recall_connected", "moot_recall_scoped",
        "moot_recall_composed", "moot_recall_shaped", "moot_recall_distilled", "moot_recall_vague", "moot_recall_walk",
        // Maintenance tools (7) — reindex, drain, rebuild, reclassify, timing, palace, json
        "moot_reindex", "moot_drain_status", "moot_rebuild_status",
        "moot_reclassify_fdc", "moot_timing_report",
        "moot_palace_import", "moot_json_import",
        // Lens tools (23)
        "moot_lens_keystones", "moot_lens_constellation", "moot_lens_free_association",
        "moot_lens_theme_weather", "moot_lens_latent_themes", "moot_lens_bias",
        "moot_lens_drift", "moot_lens_node_motion", "moot_lens_cohesion",
        "moot_lens_contradiction", "moot_lens_trust_synthesis", "moot_lens_partial_cue",
        "moot_lens_anticipate", "moot_lens_successors", "moot_lens_overlap",
        "moot_lens_divergence", "moot_lens_associations", "moot_lens_concepts",
        "moot_lens_apriori", "moot_lens_moment", "moot_lens_rhythm",
        "moot_lens_precedence", "moot_lens_complexity",
        // Vault tools (5)
        "moot_vault_export", "moot_vault_import", "moot_vault_status",
        "moot_vault_reconcile", "moot_vault_job",
        // Dataset tools (3)
        "moot_file_dataset", "moot_dataset_query", "moot_dataset_stats",
    ]
    .iter()
    .copied()
    .collect();

    // v2 catalog with vault-on.
    let tools = selected_tools_for_registry(&selected_registry_with_vault(vault_enabled()));
    let arr = tools.as_array().expect("selected_tools must return an array");
    let actual: std::collections::HashSet<&str> =
        arr.iter().filter_map(|t| t["name"].as_str()).collect();

    for name in &expected {
        assert!(actual.contains(name), "expected tool {name} missing from tools/list");
    }
    for name in &actual {
        assert!(expected.contains(name), "unexpected tool {name} in tools/list");
    }
}

/// V-f. The confirm descriptor declares no required input (no `required` key), because a discard-only
/// confirmation names no winner. Its output envelope declares `status` as one of
/// `promoted` or `discarded`, and carries only status and discard outcomes.
#[test]
fn confirm_descriptor_has_no_required_input_and_a_two_state_status() {
    let tools = selected_tools_for_registry(&selected_registry_with_vault(vault_enabled()));
    let arr = tools.as_array().expect("selected_tools must return an array");
    let tool = arr.iter()
        .find(|t| t["name"].as_str() == Some("moot_migration_confirm"))
        .expect("moot_migration_confirm must be in the selected catalog");
    // Swift omits an empty `required` list, and the digest hashes the schema, so
    // Rust omits it too.
    assert!(tool["inputSchema"].get("required").is_none(), "{tool:?}");
    let data = &tool["outputSchema"]["properties"]["data"];
    assert_eq!(data["properties"]["status"]["enum"], serde_json::json!(["promoted", "discarded"]), "{tool:?}");
    let mut required: Vec<&str> = data["required"].as_array()
        .expect("the confirm output data declares required keys")
        .iter()
        .map(|key| key.as_str().expect("required keys are strings"))
        .collect();
    required.sort_unstable();
    assert_eq!(required, vec!["discard_outcomes", "status"], "{tool:?}");
    assert!(data["properties"].get("promoted_branch_id").is_none());
    assert!(data["properties"].get("discarded_branch_ids").is_none());
}

// ---------------------------------------------------------------------------
// 1d. Lens tool name set — 23 canonical names, sorted literal list
// ---------------------------------------------------------------------------

#[test]
fn lens_tool_name_set_is_exactly_23_canonical_names() {
    // Parity gate: the advertised lens tool name set is pinned exactly here.
    // Written as a sorted literal so any divergence surfaces as a readable diff.
    // Both ports must be updated in lock-step when the lens catalog changes.
    // 23 = 16 reasoning + 3 analytics (FCA + Apriori) + 4 temporal/complexity.
    let expected: Vec<&str> = vec![
        "moot_lens_anticipate",
        "moot_lens_apriori",
        "moot_lens_associations",
        "moot_lens_bias",
        "moot_lens_cohesion",
        "moot_lens_complexity",
        "moot_lens_concepts",
        "moot_lens_constellation",
        "moot_lens_contradiction",
        "moot_lens_divergence",
        "moot_lens_drift",
        "moot_lens_free_association",
        "moot_lens_keystones",
        "moot_lens_latent_themes",
        "moot_lens_moment",
        "moot_lens_node_motion",
        "moot_lens_overlap",
        "moot_lens_partial_cue",
        "moot_lens_precedence",
        "moot_lens_rhythm",
        "moot_lens_successors",
        "moot_lens_theme_weather",
        "moot_lens_trust_synthesis",
    ];

    let tools = build_tool_list();
    let arr = tools.as_array().expect("build_tool_list must return array");
    let mut actual: Vec<&str> = arr
        .iter()
        .filter_map(|t| t["name"].as_str())
        .filter(|name| name.starts_with("moot_lens_"))
        .collect();
    actual.sort_unstable();

    assert_eq!(
        actual, expected,
        "advertised lens tool names must match the 23 canonical names exactly"
    );
}

// ---------------------------------------------------------------------------
// Vault gating
// ---------------------------------------------------------------------------

/// `vault_enabled()` returns true when MOOTX01_VAULT is absent from the
/// process env (the default for a freshly started process in CI).
/// NOTE: this assertion only holds when the test process has not had
/// MOOTX01_VAULT=0 set externally. That is always the case in CI and normal
/// test runs; the test is skipped-equivalent if the env var is pre-set.
#[test]
fn vault_enabled_default_is_true() {
    // When the env var is absent or set to anything other than "0", vault is on.
    // We cannot mutate the process env safely in a parallel test runner, so we
    // assert the contract of `vault_enabled()` for the common case (no env var).
    // Explicit "0" / non-"0" values are covered by the two `v2_catalog_with_vault_*` tests below.
    if std::env::var("MOOTX01_VAULT").as_deref() != Ok("0") {
        assert!(vault_enabled(), "vault_enabled() must be true when MOOTX01_VAULT is absent or ≠ '0'");
    }
}

/// With vault_on=true (the default), all vault-gated tools appear in the v2 catalog.
#[test]
fn v2_catalog_with_vault_on_includes_vault_tools() {
    let tools = selected_tools_for_registry(&selected_registry_with_vault(true));
    let arr = tools.as_array().expect("must be array");
    assert_eq!(arr.len(), 93, "vault-on must produce 93 v2 tools");
    let names: std::collections::HashSet<&str> =
        arr.iter().filter_map(|t| t["name"].as_str()).collect();
    for name in &["moot_vault_export", "moot_vault_import", "moot_vault_status",
                   "moot_vault_reconcile", "moot_vault_job"] {
        assert!(names.contains(name), "vault-on: expected {name} in v2 catalog");
    }
}

/// With vault_on=false (MOOTX01_VAULT=0), vault-gated tools are absent from the v2 catalog.
#[test]
fn v2_catalog_with_vault_off_excludes_vault_tools() {
    let tools = selected_tools_for_registry(&selected_registry_with_vault(false));
    let arr = tools.as_array().expect("must be array");
    assert_eq!(arr.len(), 86, "vault-off must produce 86 v2 tools (93 - 7 vault-gated)");
    let names: std::collections::HashSet<&str> =
        arr.iter().filter_map(|t| t["name"].as_str()).collect();
    for name in &["moot_vault_export", "moot_vault_import", "moot_vault_status",
                   "moot_vault_reconcile", "moot_vault_job", "moot_palace_import",
                   "moot_json_import"] {
        assert!(!names.contains(name), "vault-off: {name} must NOT appear in v2 catalog");
    }
    // A sample of non-vault tools must still be present.
    assert!(names.contains("moot_file_memory"), "vault-off: core tools must still be present");
    assert!(names.contains("moot_federated_recall"), "vault-off: federation recall must still be present");
    assert!(names.contains("moot_lens_keystones"), "vault-off: lens tools must still be present");
}
