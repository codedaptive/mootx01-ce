import Foundation

extension HNSWIndex {
    /// Read-only generation identity exposed to VectorStore for the query-site
    /// mismatch check and the lastServedGraphGeneration probe.
    public var generation: Int64 { _generation }

    /// Stamp this graph instance with the given generation. Called by
    /// VectorStore._rebuildHNSWIndexAttempt after a full rebuild, before the
    /// graph is persisted. VectorStore.rebuildHNSWIndex runs that attempt once;
    /// publishShadowGeneration runs it up to three times, after the
    /// serving-gen flip commits.
    public func setGeneration(_ gen: Int64) {
        _generation = gen
    }

    /// Float dimensionality. Derived from vectorStride.
    var dim: Int { (vectorStride ?? 0) / 4 }

    // MARK: - Observability

    /// Total node count (including tombstoned).
    public var totalCount: Int { nodes.count }

    /// Live (non-tombstoned) node count.
    public var liveCount: Int { nodes.filter { !$0.tombstoned }.count }
}
