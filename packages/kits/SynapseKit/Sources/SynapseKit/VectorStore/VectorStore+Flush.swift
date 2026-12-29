// VectorStore+Flush.swift
// Flushing the resident array to its sidecar.

extension VectorStore {

    /// Flush any pending write-behind mutations to disk.
    ///
    /// Two flush duties:
    ///
    /// 1. **Sidecar flush** — the `addPayload` binary path is write-behind: it
    ///    mutates the in-memory resident array and marks the sidecar dirty
    ///    without writing. The sidecar is persisted here; flush writes no
    ///    sidecar when nothing is dirty or when there is no sidecar. Before it touches
    ///    the sidecar, flush waits for the publication turn, so it never writes
    ///    while a publish, delete, warm load or recovery holds the turn; once it
    ///    holds the turn it writes the sidecar of the store the handle serves.
    ///    Crash safety does not depend on flush: the `vectors` table is the
    ///    durable source and the sidecar is rebuilt on the next open if it is
    ///    stale.
    ///
    /// 2. **HNSW graph flush** — encode-path inserts (`addPayload` → HNSW
    ///    mirror) and reconciled loads that add members (SPEC B-13h) mark
    ///    affected modelID partitions in `hnswGraphDirty`. This
    ///    call persists any dirty partition to the `hnsw_graph` table so the
    ///    updated topology survives process restart. No-op when no partition is
    ///    marked dirty.
    ///
    /// Call at a quiesce point (after an import loop, before process exit, or
    /// on a periodic checkpoint).
    public func flush() async throws {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        // Persist HNSW partitions dirtied by encode-path inserts or reconciled loads.
        if !hnswGraphDirty.isEmpty {
            // Snapshot and clear before the async writes so concurrent inserts
            // that arrive during the flush round-trip are captured in the NEXT
            // flush call, not silently dropped.
            let dirtyPartitions = hnswGraphDirty
            hnswGraphDirty.removeAll(keepingCapacity: false)
            for modelID in dirtyPartitions {
                try await _persistHNSWGraph(for: modelID)
            }
        }
        await _acquirePublicationTurn()
        defer { _releasePublicationTurn() }
        try await arrayStore?.flush()
    }
}
