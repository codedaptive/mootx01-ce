// VectorStore+HNSWRebuild.swift
// Bulk HNSW rebuild entry point.

extension VectorStore {

    // MARK: - HNSW graph maintenance (rebuild and BETA compaction)

    /// Rebuild the HNSW graph for one modelID partition from current float records.
    ///
    /// Fetches all float32 rows for `modelID` from the `vectors` table, then
    /// builds a fresh HNSWIndex from them with the parallel deterministic bulk
    /// build (`HNSWIndex.buildBulk`). A swap (`publishShadowGeneration`) runs
    /// the same rebuild for every model it swaps once its flip commits, so the
    /// graph matches the new generation's vectors, and retries it when the
    /// install guard abandons it. A fresh graph avoids tombstone accumulation
    /// from the incremental insert path and rebuilds the neighbour topology
    /// from the current embedding geometry.
    ///
    /// If the table has no float rows for `modelID`, any existing graph entry
    /// is removed (keeping the map consistent with the table state).
    ///
    /// A call that overlaps an open `publishShadowGeneration` flip changes
    /// nothing: the generation it read may roll back. The publish rebuilds the
    /// models it swaps after its flip commits.
    ///
    /// Install guard (SPEC B-13h): a serving write, delete or invalidation of
    /// `modelID` that lands between the table read and the install bumps the
    /// model's HNSW membership, and the graph built from the older read is
    /// abandoned: neither installed nor persisted, and the call returns
    /// normally. The graph a concurrent write already reached stays resident,
    /// or the slot stays empty and the next query loads the persisted topology.
    /// This call makes one attempt and does not retry.
    public func rebuildHNSWIndex(for modelID: String) async throws {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        _ = try await _rebuildHNSWIndexAttempt(for: modelID)
    }

    /// What one HNSW rebuild attempt did for its model (SPEC B-13h).
    enum HNSWRebuildOutcome: Equatable, Sendable {
        /// The attempt brought the model's HNSW lane up to its table read: it
        /// installed and persisted a graph, or, reading no float rows, dropped
        /// the resident graph and deleted the persisted rows.
        case applied
        /// The attempt changed nothing: an open publish flip overlapped its
        /// reads, or a serving write, delete or invalidation of the model
        /// landed between its membership stamp and its install.
        case abandoned
    }

    /// Rebuild attempts `publishShadowGeneration` makes for each model it
    /// swaps (SPEC B-13h). An attempt the install guard abandons
    /// is retried with a fresh flip epoch and membership stamp; once this many
    /// have abandoned, the swap itself installs and persists no graph for the
    /// model, the exact index answers its queries, and a later standalone
    /// `rebuildHNSWIndex(for:)` or the model's next swap may still build one.
    /// A standalone `rebuildHNSWIndex(for:)` makes one attempt.
    static let swapHNSWRebuildAttempts = 3
}
