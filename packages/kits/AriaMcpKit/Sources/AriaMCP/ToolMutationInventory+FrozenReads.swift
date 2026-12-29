extension ToolMutationInventory {
    /// Tools whose frozen decision is made per call from their `command`
    /// argument rather than from the tool name, mapped to the commands that
    /// only read. The dispatcher lets a listed command through and refuses
    /// every other value, including a missing or unknown command, so the
    /// tool's adapter never learns about posture.
    ///
    /// `memory` (the Anthropic memory_20250818 adapter, opt-in via
    /// `MOOTX01_MEMORY_TOOL=1`): `view` lists a directory or reads a file;
    /// `create`, `str_replace`, `insert`, `delete`, and `rename` capture or
    /// withdraw drawers.
    public static let frozenReadCommands: [String: Set<String>] = [
        "memory": ["view"],
    ]

    /// The tool names classified per call by `frozenReadCommands`.
    public static var commandClassifiedTools: Set<String> {
        Set(frozenReadCommands.keys)
    }

    /// Pure reads a frozen dispatcher lets through unconditionally. Explicit
    /// on purpose: the completeness test fails, naming the tool, when an
    /// advertised name is in none of the three frozen sets, so the read set
    /// is a triage decision and never a fall-through.
    public static let frozenReadTools: Set<String> = [
        // Surface help: capability discovery, always a pure read.
        "moot_help",
        // Tier 1-5 interface reads.
        "moot_memory_search", "moot_memory_list", "moot_memory_get",
        "moot_memory_recall_transcript",
        // Similar recall: nearest drawers by whole-record vector, pure read.
        "moot_recall_similar",
        "moot_connection_search", "moot_connection_map", "moot_connection_proposals",
        "moot_fact_search", "moot_fact_timeline",
        "moot_read_journal",
        "moot_estate_status", "moot_estate_map", "moot_estate_ping",
        // Maintenance and diagnostics that only report.
        "moot_drain_status", "moot_rebuild_status", "moot_timing_report",
        // Monitoring inspection: reads daemon telemetry state without changing it.
        // moot_monitoring_set (the write path) lives in mutationTools.
        "moot_monitoring_status",
        // Recall settings status: reports the recall effort / candidate pick
        // in force and the preferences table's value without changing either.
        // The set tools (the write path) live in mutationTools.
        "moot_recall_effort_status", "moot_recall_candidate_pick_status",
        // Jev judge status: reports the switch and whether a key is set, never
        // the key, without changing either.
        "moot_jev_judge_status",
        // Fact quality level status: reports every fact kind's level without
        // changing any.
        "moot_fact_quality_level_status",
        // Grant-authorized federated read (v2 name: moot_federated_recall).
        "moot_federated_recall",
        // Recipe reads: catalogs and the recall family.
        "moot_list_lenses", "moot_list_recipes",
        "moot_recall_precise", "moot_recall_temporal", "moot_recall_shaped",
        "moot_recall_connected", "moot_recall_distilled", "moot_recall_vague",
        "moot_recall_walk", "moot_recall_scoped", "moot_recall_composed",
        // Grounded synthesis: reads candidates via recall and generates text;
        // writes no drawer, packet, journal, meta, trace, or reward — pure read.
        // A frozen serve must answer it.
        "moot_synthesize",
        // The 23 reasoning lenses.
        "moot_lens_anticipate", "moot_lens_apriori", "moot_lens_associations",
        "moot_lens_bias", "moot_lens_cohesion", "moot_lens_complexity",
        "moot_lens_concepts", "moot_lens_constellation", "moot_lens_contradiction",
        "moot_lens_divergence", "moot_lens_drift", "moot_lens_free_association",
        "moot_lens_keystones", "moot_lens_latent_themes", "moot_lens_moment",
        "moot_lens_node_motion", "moot_lens_overlap", "moot_lens_partial_cue",
        "moot_lens_precedence", "moot_lens_rhythm", "moot_lens_successors",
        "moot_lens_theme_weather", "moot_lens_trust_synthesis",
        // Vault status and job lookup report on completed work.
        "moot_vault_status", "moot_vault_job",
        // Dataset reads.
        "moot_dataset_query", "moot_dataset_stats",
    ]
}
