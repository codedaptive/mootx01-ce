// TopologyEdgeCounts.swift: a topology snapshot's edge counts by kind, as `/api/topology/estates` serves them.

/// Edge counts by kind: `{"tunnel":N,"kgFact":N,"lattice":N}`.
public struct TopologyEdgeCounts: Codable, Sendable, Equatable {
    public let tunnel: Int
    public let kgFact: Int
    /// Edges the snapshot types `nmf_bond`.
    public let lattice: Int

    public init(tunnel: Int, kgFact: Int, lattice: Int) {
        self.tunnel = tunnel
        self.kgFact = kgFact
        self.lattice = lattice
    }

    /// Count snapshot edge types: "tunnel", "kgFact" and "nmf_bond" (lattice).
    /// A missing type (nil) or any other type is not counted.
    public init(edgeTypes: [String?]) {
        func count(_ type: String) -> Int { edgeTypes.filter { $0 == type }.count }
        self.init(tunnel: count("tunnel"), kgFact: count("kgFact"), lattice: count("nmf_bond"))
    }
}
