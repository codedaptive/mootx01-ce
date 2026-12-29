// PermissionsWriter+Classify.swift
//
// The tier tables and the classifier that gives a tool its default tier.

import Foundation
import AriaMCP

extension PermissionsWriter {
    /// Reads: no estate content is created, changed, or removed. Includes
    /// diagnostics, pure listings, every search/recall shape, every
    /// reasoning lens (all read the estate, none write it), and the
    /// federated read (its own grant-authorization gate, GLK-side, governs
    /// what it can reach — the tool call itself is a read).
    private static let readTools: Set<String> = [
        "moot_estate_status", "moot_estate_ping", "moot_drain_status",
        // Audit-derived timing metrics — pure audit-log read.
        "moot_timing_report",
        "moot_list_lenses", "moot_list_recipes",
        // Grounded synthesis reads candidates and generates text; it writes
        // no drawer, packet, journal, meta, trace or reward.
        "moot_synthesize",
        "moot_vault_status", "moot_vault_job",
        "moot_memory_search", "moot_memory_get", "moot_memory_list",
        "moot_recall_precise", "moot_recall_connected", "moot_recall_scoped", "moot_recall_composed", "moot_recall_shaped",
        "moot_recall_distilled", "moot_recall_vague",
        // Walk ladder + temporal recall: read-only recall recipes, same
        // class as their recall_* siblings above.
        "moot_recall_walk", "moot_recall_temporal",
        "moot_fact_search", "moot_fact_timeline",
        "moot_connection_search", "moot_connection_map", "moot_connection_proposals",
        "moot_estate_map", "moot_read_journal",
        // Grant-authorized federated read.
        "moot_federated_recall",
        // Surface help: capability discovery, always a pure read.
        "moot_help",
        // Transcript recall: reads session transcript, no estate writes.
        "moot_memory_recall_transcript",
        // Similar recall: nearest drawers by whole-record vector, no estate writes.
        "moot_recall_similar",
        // Monitoring inspection: reads daemon telemetry state without changing it.
        "moot_monitoring_status",
        // Recall settings status: reports the recall effort / candidate pick
        // in force without changing them (the set tools ask, via the
        // mutation inventory).
        "moot_recall_effort_status", "moot_recall_candidate_pick_status",
        // Jev judge status: reports the switch and whether a key is set, never
        // the key (the set tool asks, via the mutation inventory).
        "moot_jev_judge_status",
        // Fact quality level status: reports every fact kind's level without
        // changing any (the set tool asks, via the mutation inventory).
        "moot_fact_quality_level_status",
        // Dataset reads: query rows / column stats are read-only.
        "moot_dataset_query", "moot_dataset_stats",
        "moot_lens_anticipate", "moot_lens_apriori", "moot_lens_associations", "moot_lens_bias",
        "moot_lens_cohesion", "moot_lens_complexity", "moot_lens_concepts", "moot_lens_constellation",
        "moot_lens_contradiction", "moot_lens_divergence", "moot_lens_drift", "moot_lens_free_association",
        "moot_lens_keystones", "moot_lens_latent_themes", "moot_lens_moment", "moot_lens_node_motion",
        "moot_lens_overlap", "moot_lens_partial_cue", "moot_lens_precedence", "moot_lens_rhythm",
        "moot_lens_successors", "moot_lens_theme_weather", "moot_lens_trust_synthesis",
        // Maintenance read: reports derived-state rebuild progress.
        // Read-only; safe to poll while moot_reindex settles.
        "moot_rebuild_status",
    ]

    /// Memory edits the installer allows without a prompt. They stay in
    /// `ToolMutationInventory.mutationTools`, so a frozen serve still refuses
    /// them; this table only sets their installer tier, which `classify`
    /// checks after the destructive table and before the mutation table.
    private static let allowedMutationTools: Set<String> = [
        "moot_confirm_memory",
        "moot_move_memory",
        "moot_retire_fact",
        "moot_update_memory",
        "moot_withdraw_memory",
    ]

    // The additive-write, mutation and destructive sets live in AriaMcpKit
    // (`ToolMutationInventory`), the kit that owns the tool surface: the
    // tiered installer default here and the frozen serve posture in the
    // dispatcher read the same tables, so a new mutating tool is triaged
    // once. `readTools` and `allowedMutationTools` are installer-local.
    //
    // The allow tier holds the reads, the additive writes (such as
    // `moot_file_memory`, which creates new content and changes nothing
    // already committed) and `allowedMutationTools`. The server applies no
    // grant floor: a memory filed with no sensitivity named files as normal.

    /// Every tool name this module has explicitly triaged into a tier: the
    /// read, additive-write, mutation and destructive tables
    /// (`allowedMutationTools` is a subset of the mutation table).
    /// Exposed so a test can assert this set equals the REAL tool inventory
    /// — a tool the classification tables have not been updated for must
    /// fail that test, not silently fall through `classify`'s safe-middle
    /// default into `ask` unnoticed.
    public static var explicitlyClassifiedTools: Set<String> {
        readTools
            .union(ToolMutationInventory.additiveWriteTools)
            .union(ToolMutationInventory.mutationTools)
            .union(ToolMutationInventory.destructiveTools)
    }

    /// Classify a bare tool name (no MCP prefix) into its default tier
    /// (MOOTX01_CLI_SPEC § 5.24). Checked in order:
    /// `ToolMutationInventory.destructiveTools` deny; `allowedMutationTools`
    /// allow; every other `ToolMutationInventory.mutationTools` entry asks;
    /// `readTools` and `ToolMutationInventory.additiveWriteTools` allow.
    ///
    /// Exhaustive name-table based: a pattern-only classifier would put every tool that
    /// wasn't a diagnostic or a destructive purge into `ask`, including every pure read
    /// (all lenses, memory_search, recalls, fact/connection search, read_journal). Those
    /// reads would be unusable from real permission prompts. Verb semantics cannot be
    /// inferred from a generic name pattern the way "ends in _status" can: nothing about
    /// the string "moot_dream" says "mutation", and nothing about "moot_recall_shaped"
    /// says "read" via suffix alone. The source of truth is therefore the explicit
    /// `readTools`, `allowedMutationTools`, `ToolMutationInventory.additiveWriteTools`,
    /// `.mutationTools` and `.destructiveTools` tables, not a pattern match.
    ///
    /// A tool absent from every table (an untriaged addition to the
    /// surface) still lands in `ask`, the safe middle — but
    /// `explicitlyClassifiedTools` lets a test catch that omission instead
    /// of shipping it silently.
    public static func classify(_ tool: String) -> Tier {
        if ToolMutationInventory.destructiveTools.contains(tool) { return .deny }
        if allowedMutationTools.contains(tool) { return .allow }
        if ToolMutationInventory.mutationTools.contains(tool) { return .ask }
        if readTools.contains(tool) || ToolMutationInventory.additiveWriteTools.contains(tool) { return .allow }
        // Untriaged tool — safe middle; see explicitlyClassifiedTools.
        return .ask
    }
}
