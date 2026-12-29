// TopologyBridges.swift: the live tunnel and kgFact edges between two containers, counted per pair.

/// Bridges between containers: wings (`wingBridges`) or the rooms of one wing
/// (`roomBridges`).
enum TopologyBridges {
    /// Count the live tunnel and kgFact edges whose endpoints sit in two
    /// different containers.
    ///
    /// - Parameter container: The container of an endpoint, or nil when the
    ///   endpoint is outside every counted container (the edge is skipped).
    /// - Returns: One row per (unordered pair, edgeType) with `source < target`
    ///   in byte order, ordered by `edgeCount` descending, then `source`,
    ///   `target` and `edgeType` ascending (byte order).
    static func count(_ edges: [TopologyLevelEdgeDecode], container: (String) -> String?) -> [TopologyWireBridge] {
        struct Key: Hashable { let source: String; let target: String; let edgeType: String }
        var counts: [Key: Int] = [:]
        for edge in edges where edge.isLive && (edge.edgeType == "tunnel" || edge.edgeType == "kgFact") {
            guard let a = container(edge.source), let b = container(edge.target), a != b else { continue }
            let ordered = a.utf8.lexicographicallyPrecedes(b.utf8)
            counts[Key(source: ordered ? a : b, target: ordered ? b : a, edgeType: edge.edgeType), default: 0] += 1
        }
        return counts
            .map { TopologyWireBridge(source: $0.key.source, target: $0.key.target, edgeType: $0.key.edgeType, edgeCount: $0.value) }
            .sorted { l, r in
                if l.edgeCount != r.edgeCount { return l.edgeCount > r.edgeCount }
                if l.source != r.source { return l.source.utf8.lexicographicallyPrecedes(r.source.utf8) }
                if l.target != r.target { return l.target.utf8.lexicographicallyPrecedes(r.target.utf8) }
                return l.edgeType.utf8.lexicographicallyPrecedes(r.edgeType.utf8)
            }
    }
}
