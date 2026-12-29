//! `MUTATION_TOOLS`: the tools that change state already committed.

/// Mutations of existing state: something already committed changes shape,
/// is superseded, moves, or a background process alters estate-wide
/// indexes/consolidation state. A frozen serve refuses every tool in this set.
/// The installer's permission tier for a member is set by MOOTX01_CLI_SPEC 5.24
/// and is not Ask for every member; pure reads do not belong in this set.
pub const MUTATION_TOOLS: &[&str] = &[
    "moot_update_memory", "moot_move_memory", "moot_withdraw_memory", "moot_confirm_memory",
    "moot_retire_fact", "moot_migration_confirm", "moot_migration_run",
    "moot_reindex", "moot_reclassify_fdc", "moot_dream",
    "moot_palace_import", "moot_vault_import", "moot_vault_export", "moot_vault_reconcile",
    // Seed-file JSON import: reads a seed file from the filesystem and
    // bulk-writes the estate — same Ask posture as palace/vault import.
    "moot_json_import",
    // Dataset import: creates a backend table and can read a csv_path from
    // the filesystem — same Ask posture as palace/vault import.
    "moot_file_dataset",
    // Monitoring set: mutates daemon telemetry state, so a frozen serve
    // refuses it (moot_monitoring_status is a read-only report).
    "moot_monitoring_set",
    // Recall settings set: each writes one server setting the cross-encoder
    // stage reads (recall effort, candidate pick) to the estate's preferences
    // table and the running coordinator; a frozen serve takes them from the mootx01 commands
    // instead. The status tools are pure reads in FROZEN_READ_TOOLS.
    "moot_recall_effort_set",
    "moot_recall_candidate_pick_set",
    // Jev judge set: writes the estate's Jev judge rows (the switch and the
    // TypeSafe API key); a frozen serve takes them from `mootx01 jev-judge`
    // instead. The status tool is a pure read in FROZEN_READ_TOOLS.
    "moot_jev_judge_set",
    // Fact quality level set: writes one `fact_extraction.level.<kind>` row of
    // the estate's preferences table; a frozen serve takes it from `mootx01
    // preference set` instead. The status tool is a pure read in
    // FROZEN_READ_TOOLS.
    "moot_fact_quality_level_set",
    // Contradiction hunter: an estate-wide sweep. The v2 hunt keeps its
    // analysis in process memory and files nothing itself; it is in the
    // published refused set (ARIA_MCP_INTERFACE §12.2), so the installer asks
    // and a frozen serve refuses it.
    // Proposal files selected candidates as new PROPOSED contradiction tunnels
    // or reports Existing or Settled outcomes. Settled reflects withdrawn or
    // superseded history or decline-policy suppression; it does not transition
    // an existing PROPOSED tunnel. Review separately records endorsements,
    // model objections or user verdicts; only a user rejection permanently
    // withdraws a proposed tunnel.
    "moot_hunt_contradictions", "moot_propose_contradictions", "moot_review_tunnel",
    // Fact review (contract 2.0.0 C17): accept settles a provisional fact's
    // review state; decline retires it.
    "moot_review_fact",
];
