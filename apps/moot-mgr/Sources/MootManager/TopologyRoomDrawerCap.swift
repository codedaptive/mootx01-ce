// TopologyRoomDrawerCap.swift: the room level's drawer budget and order.

/// Orders a room's drawers and keeps at most a budget of them.
enum TopologyRoomDrawerCap {
    /// `drawers` ordered representative first, then centrality descending
    /// (absent reads as 0), then id ascending (byte order), cut to `limit`.
    ///
    /// - Returns: The kept drawers and whether any were cut.
    static func capped(
        _ drawers: [TopologyLevelNodeDecode], limit: Int
    ) -> (drawers: [TopologyLevelNodeDecode], truncated: Bool) {
        let ordered = drawers.sorted { l, r in
            if l.representative != r.representative { return l.representative }
            let lc = l.centrality ?? 0, rc = r.centrality ?? 0
            if lc != rc { return lc > rc }
            return l.id.utf8.lexicographicallyPrecedes(r.id.utf8)
        }
        return (Array(ordered.prefix(limit)), ordered.count > limit)
    }
}
