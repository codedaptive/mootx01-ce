// MootManager+TopologySnapshotCounts.swift: one estate's topology snapshot counts from the stats store.

extension MootManager {
    /// The counts of the latest topology snapshot stored for `estate`.
    ///
    /// The governor keys snapshot rows by the uppercase hyphenated UUID, so the
    /// lookup uses the ASCII-uppercase of `estate`.
    ///
    /// - Returns: nil when the store is not started, the read fails, no snapshot
    ///   exists, or the snapshot is pending or undecodable.
    public func topologySnapshotCounts(estate: String) async -> TopologySnapshotCounts? {
        let key = String(decoding: estate.utf8.map { (0x61...0x7A).contains($0) ? $0 - 0x20 : $0 }, as: UTF8.self)
        guard let store = try? requireStore(),
              let data = try? await store.latestTopologySnapshot(estate: key)
        else { return nil }
        return TopologySnapshotCounts.read(data)
    }
}
