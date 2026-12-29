// TopologyEdgeCap.swift: the room level's edge budget.

/// Keeps a room's edges wire- and GPU-bounded without erasing their structural
/// shape.
enum TopologyEdgeCap {
    /// At most `limit` of `edges`. A deterministic spanning forest of the
    /// non-classification edges (not `nmf_bond`, not `lattice`) is kept first;
    /// the remaining slots prefer, in order: tunnel, kgFact, association, other;
    /// an edge touching a representative drawer; greater weight; then source,
    /// target and edgeType ascending.
    ///
    /// - Returns: `edges` unchanged when it fits; [] when `limit` is not positive.
    static func bounded(
        _ edges: [TopologyLevelEdgeDecode], drawers: [TopologyLevelNodeDecode], limit: Int
    ) -> [TopologyLevelEdgeDecode] {
        guard limit > 0, edges.count > limit else { return limit > 0 ? edges : [] }
        let representatives = Set(drawers.filter(\.representative).map(\.id))
        func typePriority(_ type: String) -> Int {
            switch type {
            case "tunnel": 0
            case "kgFact": 1
            case "association": 2
            default: 3
            }
        }
        let ranked = edges.indices.sorted { lhs, rhs in
            let l = edges[lhs], r = edges[rhs]
            let lp = typePriority(l.edgeType), rp = typePriority(r.edgeType)
            if lp != rp { return lp < rp }
            let lr = representatives.contains(l.source) || representatives.contains(l.target)
            let rr = representatives.contains(r.source) || representatives.contains(r.target)
            if lr != rr { return lr }
            let lw = l.weight ?? 0, rw = r.weight ?? 0
            if lw != rw { return lw > rw }
            if l.source != r.source { return l.source < r.source }
            if l.target != r.target { return l.target < r.target }
            if l.edgeType != r.edgeType { return l.edgeType < r.edgeType }
            return lhs < rhs
        }

        var parent = Dictionary(drawers.map { ($0.id, $0.id) }, uniquingKeysWith: { first, _ in first })
        func root(_ id: String) -> String {
            var value = id
            while let next = parent[value], next != value { value = next }
            var cursor = id
            while let next = parent[cursor], next != cursor {
                parent[cursor] = value
                cursor = next
            }
            return value
        }
        var forest = Set<Int>()
        for index in ranked {
            let edge = edges[index]
            if edge.edgeType == "nmf_bond" || edge.edgeType == "lattice" { continue }
            let sourceRoot = root(edge.source)
            let targetRoot = root(edge.target)
            if sourceRoot != targetRoot {
                parent[targetRoot] = sourceRoot
                forest.insert(index)
            }
        }

        let kept = ranked.filter { forest.contains($0) } + ranked.filter { !forest.contains($0) }
        return kept.prefix(limit).map { edges[$0] }
    }
}
