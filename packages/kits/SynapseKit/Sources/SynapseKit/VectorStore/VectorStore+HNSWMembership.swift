// VectorStore+HNSWMembership.swift
// HNSW lane invalidation and membership epochs.

extension VectorStore {

    /// Invalidate the HNSW lane for one modelID partition after a durable
    /// mutation (delete / replace / reconcile / batch write) touched its rows.
    ///
    /// Drops the in-memory graph, the live-count seed, and the partition's
    /// dirty flag (every `floatIndices` invalidation must be
    /// paired with this, or `findNearestFloat` keeps serving the stale graph —
    /// HNSW nodes own raw vector bytes, so deleted/replaced content would
    /// surface from memory after the durable rows are gone).
    ///
    /// Persisted `hnsw_graph` rows are deliberately NOT deleted here: the next
    /// qualifying `findNearestFloat` reloads them via `_loadHNSWGraphIfPresent`,
    /// which re-derives every node's bytes from the `vectors` table — nodes
    /// whose row was deleted load as placeholder tombstones and cannot surface.
    /// The load also inserts serving-generation rows written since the persist
    /// (SPEC B-13h), so every batch row is a member of the next served graph.
    /// The dirty flag IS dropped so a later `flush()` does not see a dirty
    /// partition with no in-memory graph and persist-delete those
    /// still-serviceable rows.
    ///
    /// Bumps the model's HNSW membership epoch with the drop: a rebuild or
    /// load whose table read preceded this mutation abandons its install
    /// (SPEC B-13h install guard), so it cannot put the dropped rows back.
    func _invalidateHNSWLane(for modelID: String) {
        _bumpHNSWMembership(for: modelID)
        hnswIndices.removeValue(forKey: modelID)
        liveFloatCounts.removeValue(forKey: modelID)
        hnswGraphDirty.remove(modelID)
    }

    /// Drop every resident HNSW graph, live float count and dirty flag at
    /// once. Used by the whole-record float vacuum after the `hnsw_graph`
    /// rows are deleted: the graphs described rows that are gone. Bumps the
    /// store-wide membership epoch, so every in-flight rebuild or load abandons.
    func _invalidateAllHNSWLanes() {
        _bumpAllHNSWMembership()
        hnswIndices.removeAll()
        liveFloatCounts.removeAll()
        hnswGraphDirty.removeAll()
    }

    // MARK: - HNSW install guard (SPEC B-13h)

    /// The membership state a rebuild, load or exact float-index build reads
    /// under: the store-wide and per-model HNSW membership epochs, taken
    /// before its table read.
    struct HNSWMembershipStamp: Equatable, Sendable {
        /// `hnswMembershipEpochAll` when the stamp was taken.
        let all: UInt64
        /// `hnswMembershipEpochs[modelID]` (0 when absent) when the stamp was taken.
        let model: UInt64
    }

    /// Stamp the HNSW membership state of `modelID`. A rebuild, load or exact
    /// float-index build takes it before its table read and passes it to
    /// `_hnswMembershipUnchanged` at its install. Internal so tests can read
    /// whether a write moved the epoch.
    func _hnswMembershipStamp(for modelID: String) -> HNSWMembershipStamp {
        HNSWMembershipStamp(all: hnswMembershipEpochAll, model: hnswMembershipEpochs[modelID] ?? 0)
    }

    /// True when no serving write or lane drop of `modelID` (or of every
    /// model) landed since `stamp` was taken, so a graph or exact index built
    /// from a table read made after the stamp holds the model's current
    /// serving rows.
    func _hnswMembershipUnchanged(since stamp: HNSWMembershipStamp, for modelID: String) -> Bool {
        _hnswMembershipStamp(for: modelID) == stamp
    }

    /// Record a serving change to `modelID`'s float rows. Called after the
    /// table commit and before the matching mirror or drop reads
    /// `hnswIndices`: a graph installed before the bump receives the change
    /// from that mirror or drop, and a build that read the table before the
    /// commit and installs after the bump sees a changed stamp and abandons.
    func _bumpHNSWMembership(for modelID: String) {
        hnswMembershipEpochs[modelID, default: 0] &+= 1
    }

    /// Record a change that drops every model's HNSW lane at once.
    private func _bumpAllHNSWMembership() {
        hnswMembershipEpochAll &+= 1
    }
}
