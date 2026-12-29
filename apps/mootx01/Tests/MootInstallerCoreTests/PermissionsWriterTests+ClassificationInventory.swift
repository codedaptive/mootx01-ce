// PermissionsWriterTests+ClassificationInventory.swift
//
// The classification table against the pinned inventory and the live tool projection.
// Part of the PermissionsWriter tests; the suite is declared in PermissionsWriterTests.swift.

import Testing
import Foundation
import AriaMCP
@testable import MootInstallerCore

extension PermissionsWriterTests {

    @Test("classify's tier tables match the pinned tool inventory")
    func classificationTableIsExhaustive() {
        let realTools: Set<String> = [
            "moot_confirm_memory", "moot_migration_confirm", "moot_connection_map",
            "moot_connection_search", "moot_connection_proposals", "moot_drain_status", "moot_dream",
            "moot_dataset_query", "moot_dataset_stats", "moot_file_dataset",
            "moot_erase_memory", "moot_estate_map", "moot_estate_ping", "moot_estate_status",
            "moot_fact_search", "moot_fact_timeline", "moot_federated_recall", "moot_file_fact",
            "moot_file_memory", "moot_hunt_contradictions",
            // Capability discovery — always a pure read.
            "moot_help",
            "moot_lens_anticipate", "moot_lens_apriori", "moot_lens_associations",
            "moot_lens_bias", "moot_lens_cohesion", "moot_lens_complexity", "moot_lens_concepts",
            "moot_lens_constellation", "moot_lens_contradiction", "moot_lens_divergence",
            "moot_lens_drift", "moot_lens_free_association", "moot_lens_keystones",
            "moot_lens_latent_themes", "moot_lens_moment", "moot_lens_node_motion",
            "moot_lens_overlap", "moot_lens_partial_cue", "moot_lens_precedence", "moot_lens_rhythm",
            "moot_lens_successors", "moot_lens_theme_weather", "moot_lens_trust_synthesis",
            "moot_json_import",
            "moot_link_memories", "moot_list_lenses", "moot_list_recipes", "moot_memory_get",
            "moot_memory_list", "moot_memory_search",
            // Reads session transcript; no estate writes.
            "moot_memory_recall_transcript",
            // Migration candidate evaluation mutates branch/storage state; Ask tier.
            "moot_migration_run",
            "moot_monitoring_status",
            // Write path for daemon telemetry; Ask tier.
            "moot_monitoring_set",
            "moot_move_memory",
            "moot_palace_import",
            // Proposes contradiction candidates for human review; Ask tier.
            "moot_propose_contradictions",
            "moot_read_journal", "moot_recall_connected", "moot_recall_scoped", "moot_recall_composed", "moot_recall_distilled",
            // Show the server recall settings; Allow tier.
            "moot_recall_effort_status", "moot_recall_candidate_pick_status",
            // Set the server recall settings; Ask tier.
            "moot_recall_effort_set", "moot_recall_candidate_pick_set",
            // Show the Jev judge setting (Allow tier) and set it (Ask tier).
            "moot_jev_judge_status", "moot_jev_judge_set",
            // Show the fact quality levels (Allow tier) and set one (Ask tier).
            "moot_fact_quality_level_status", "moot_fact_quality_level_set",
            "moot_recall_precise", "moot_recall_shaped", "moot_recall_temporal",
            "moot_recall_vague", "moot_recall_walk",
            // Nearest drawers by whole-record vector; Allow tier.
            "moot_recall_similar",
            "moot_reclassify_fdc", "moot_reindex", "moot_retire_fact", "moot_timing_report",
            "moot_review_tunnel",
            // Accepts or retires a provisional fact; Ask tier.
            "moot_review_fact",
            "moot_synthesize", "moot_update_memory", "moot_vault_export", "moot_vault_import",
            "moot_vault_job", "moot_vault_reconcile", "moot_vault_status", "moot_withdraw_memory",
            "moot_write_journal",
            // Rebuild-progress diagnostic; Allow tier.
            "moot_rebuild_status",
        ]
        let classified = PermissionsWriter.explicitlyClassifiedTools
        let untriaged = realTools.subtracting(classified)
        #expect(untriaged.isEmpty, "real tool(s) with no explicit tier classification: \(untriaged.sorted())")

        let stale = classified.subtracting(realTools)
        #expect(stale.isEmpty, "classification table names tool(s) absent from the pinned inventory: \(stale.sorted())")
    }

    /// Check that every live projected tool has an explicit classification
    /// under every opt-in flag combination.
    ///
    /// Only `moot_`-prefixed tools are checked: the `memory` tool (Anthropic
    /// adapter, opt-in via MOOTX01_MEMORY_TOOL) is not managed by the
    /// installer and therefore not in the classification tables.
    @Test("every moot_ tool reachable under any flag combination is explicitly classified")
    func classificationCoversLiveProjectionUnderAllFlags() {
        // Four combinations: MOOTX01_VAULT × MOOTX01_MEMORY_TOOL.
        let flagCombinations: [[String: String]] = {
            var combos: [[String: String]] = []
            for vault in ["1", "0"] {
                for memory in ["0", "1"] {
                    combos.append(["MOOTX01_VAULT": vault, "MOOTX01_MEMORY_TOOL": memory])
                }
            }
            return combos
        }()

        let classified = PermissionsWriter.explicitlyClassifiedTools

        for env in flagCombinations {
            let projected = ToolProjection.tools(environment: env)
                .map(\.name)
                .filter { $0.hasPrefix("moot_") }
            let unclassified = Set(projected).subtracting(classified)
            #expect(
                unclassified.isEmpty,
                "live tool(s) with no tier classification under \(env): \(unclassified.sorted())"
            )
        }
    }
}
