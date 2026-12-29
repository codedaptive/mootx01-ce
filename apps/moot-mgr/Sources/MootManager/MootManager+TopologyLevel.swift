// MootManager+TopologyLevel.swift: one v4 topology level from the stats store.

extension MootManager {
    /// The v4 `level` payload of the latest topology snapshot stored for `estate`.
    ///
    /// The governor keys snapshot rows by the uppercase hyphenated UUID, so the
    /// lookup uses the ASCII-uppercase of `estate`; `estate` absent, empty or
    /// `all` reads the newest snapshot across estates. No row, bytes that do not
    /// decode, or a pending snapshot give the pending payload.
    ///
    /// - Throws: `ManagerError.notStarted` or the store's read error.
    func topologyLevelPayload(estate: String?, level: TopologyLevel) async throws -> TopologyLevelPayload {
        let store = try requireStore()
        let named = estate.flatMap { $0.isEmpty ? nil : $0 }
        let key = named.flatMap { $0 == "all" ? nil :
            String(decoding: $0.utf8.map { (0x61...0x7A).contains($0) ? $0 - 0x20 : $0 }, as: UTF8.self) }
        let snapshot = try await store.latestTopologySnapshot(estate: key).flatMap(TopologyLevelSnapshot.read)
        return level.payload(snapshot: snapshot, estate: named ?? "all")
    }
}
