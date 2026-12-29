// SurfacedRecallLedger.swift — per-session record of drawer ids surfaced to the
// AI client by `moot_memory_search`.
//
// The ledger is the ARIA boundary implementation of the trace-reward wiring.
// When `moot_memory_search` surfaces a
// drawer, its id is recorded here with the wall-clock time of the recall.
// When a subsequent dereference verb (`moot_memory_get`,
// `moot_withdraw_memory`, `moot_update_memory`, `moot_confirm_memory`,
// `moot_move_memory`) acts on a drawer id that is present in the ledger,
// `AriaV2SurfacedRecallUsageLedger.recordDereferenced` calls
// `kit.markRecallUsed` so the dreaming daemon's reward sweep later assigns
// reward 1.0.
//
// Scope of "used" (surfaced, then dereferenced, in the same session):
//   - "surfaced" = the id appeared in a `moot_memory_search` result within
//     the current stdio / HTTP session.
//   - "used" = the same id appears in a later dereference call.
//   - Graph verbs (`moot_link_memories`, `moot_connection_map`) are NOT
//     dereference verbs in v1 (a known read-only blind spot).
//
// Session scope: one ledger per `ToolDispatcher` instance, i.e., one per
// stdio connection or HTTP session. Entries are never pruned during the
// session; memory footprint is bounded by session length × average result
// set size.

import Foundation

/// Session-scoped ledger of drawer ids that were returned to the AI client
/// by `moot_memory_search`. Thread-safe via Swift actor isolation.
///
/// Use `recordSurfaced(_:at:)` after a `moot_memory_search` call.
/// Use `entry(for:)` from a dereference verb to retrieve the entry that
/// enables reward-trace marking.
actor SurfacedRecallLedger: Sendable {

    // map: drawerID → LedgerEntry (last surfacedAt wins on duplicates)
    private var inner: [String: LedgerEntry] = [:]

    /// Create a new empty ledger.
    init() {}

    /// Record that `drawerIDs` were just surfaced by `moot_memory_search`.
    ///
    /// `at` is the wall-clock time of the recall. Any existing entry for the
    /// same id is overwritten with the latest `surfacedAt` so the retention
    /// window stays current.
    func recordSurfaced(_ drawerIDs: [String], at surfacedAt: Date) {
        for id in drawerIDs {
            inner[id] = LedgerEntry(drawerID: id, surfacedAt: surfacedAt)
        }
    }

    /// Look up the ledger entry for `drawerID`. Returns `nil` if the id was
    /// never surfaced in this session.
    func entry(for drawerID: String) -> LedgerEntry? {
        inner[drawerID]
    }

    /// Returns true if `drawerID` was surfaced in this session.
    func contains(_ drawerID: String) -> Bool {
        inner[drawerID] != nil
    }
}
