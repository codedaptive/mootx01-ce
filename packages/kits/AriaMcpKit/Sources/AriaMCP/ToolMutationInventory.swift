// The frozen dispatcher reads two tables the installer does not:
// `frozenReadCommands` (tools whose frozen decision is made per call from
// their `command` argument), and `frozenReadTools` (the explicit allow-list
// of pure reads). Every reachable tool name is in exactly one of
// the read set, the refused set, or the command-classified set;
// FrozenPostureTests holds that invariant against the live projection under
// every opt-in flag, so a new tool cannot reach a frozen serve unclassified.

/// Tool names, by the kind of change they make to committed estate state,
/// plus the frozen-posture allow-lists.
public enum ToolMutationInventory {

    /// Additive-unconfirmed writes: create NEW content; nothing already
    /// committed is changed, moved, or removed. Same risk class as a read
    /// from the user's perspective — undoable by withdrawing/retiring the
    /// new row, never a mutation of prior state.
    public static let additiveWriteTools: Set<String> = [
        "moot_file_memory", "moot_file_fact", "moot_write_journal", "moot_link_memories",
    ]

    /// Mutations of existing state: something already committed changes
    /// shape, is superseded, moves, or a background process alters
    /// estate-wide indexes/consolidation state. A frozen serve refuses every
    /// tool in this set. The installer's permission tier for a member is set by
    /// MOOTX01_CLI_SPEC 5.24 and is not Ask for every member; pure reads do not
    /// belong in this set.
    public static let mutationTools: Set<String> = [
        "moot_update_memory", "moot_move_memory", "moot_withdraw_memory", "moot_confirm_memory",
        "moot_retire_fact", "moot_migration_confirm", "moot_migration_run",
        "moot_reindex", "moot_reclassify_fdc", "moot_dream",
        "moot_palace_import", "moot_vault_import", "moot_vault_export", "moot_vault_reconcile",
        // Seed-file JSON import: reads a seed file from the
        // filesystem and bulk-writes the estate — same Ask posture as
        // palace/vault import.
        "moot_json_import",
        // Dataset import: creates a backend table and can read a
        // csv_path from the filesystem — same Ask posture as palace/vault import.
        "moot_file_dataset",
        // Monitoring set: writes the daemon telemetry enabled/disabled flag.
        // moot_monitoring_status is a pure read (inspection only) and lives
        // in frozenReadTools.
        "moot_monitoring_set",
        // Recall settings set: each writes one server setting the
        // cross-encoder stage reads (recall effort, candidate pick) to the
        // estate's preferences table and the running kit; a frozen serve takes them from
        // the mootx01 commands instead. The status tools are pure reads and
        // live in frozenReadTools.
        "moot_recall_effort_set", "moot_recall_candidate_pick_set",
        // Jev judge set: writes the estate's Jev judge rows (the switch and
        // the TypeSafe API key); a frozen serve takes them from `mootx01
        // jev-judge` instead. The status tool is a pure read in frozenReadTools.
        "moot_jev_judge_set",
        // Fact quality level set: writes one `fact_extraction.level.<kind>` row
        // of the estate's preferences table; a frozen serve takes it from
        // `mootx01 preference set` instead. The status tool is a pure read in
        // frozenReadTools.
        "moot_fact_quality_level_set",
        // Contradiction hunter: an estate-wide sweep. The v2 hunt keeps its
        // analysis in process memory and files nothing itself; it is in the
        // published refused set (ARIA_MCP_INTERFACE §12.2), so the installer
        // asks and a frozen serve refuses it.
        // Proposal files the selected candidates as contradiction tunnels and
        // can settle an existing PROPOSED tunnel (PROPOSED → SETTLED): a change
        // to committed state, the same act review performs. Review settles a
        // proposed tunnel's lifecycle, and rejection is durable (never
        // re-proposed).
        "moot_hunt_contradictions", "moot_propose_contradictions", "moot_review_tunnel",
        // Fact review (contract 2.0.0 C17): accept settles a provisional
        // fact's review state; decline retires it.
        "moot_review_fact",
    ]

    /// Destructive, irreversible: hard-deletes content from the estate.
    public static let destructiveTools: Set<String> = ["moot_erase_memory"]

    /// Every tool a frozen dispatcher refuses by name: anything that writes,
    /// mutates, or deletes. Erasure is refused with the rest — a snapshot
    /// that could be erased through is not a snapshot.
    public static var frozenRefusedTools: Set<String> {
        additiveWriteTools.union(mutationTools).union(destructiveTools)
    }
}
