import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateTypes

/// Free association: the conscious "what this reminds me of" recipe (Lens 3,
/// Structure). Spreads activation from a seed drawer over a wing's
/// drawer-to-drawer tunnel graph and returns the top-k most-activated
/// memories.
///
/// The entry point is `FreeAssociationLens`. The suffix avoids shadowing
/// the `Association` result type.
///
/// Layer discipline (SPEC § 7 B-1/B-2, § 9 I-1/I-2): the recipe only SEQUENCES.
/// It reads the graph via GLK (`recallTunnels`) and walks via NeuronKit
/// (`spreadingActivation`, which surfaces SubstrateML's restart random walk).
/// It implements no algorithm and reaches no substrate kit directly.
/// No capability gate: this is a structural graph read, not a declared
/// `NeuronKitCapability` reasoning function. Read-only, with no estate write
/// (B-6, I-6).
public enum FreeAssociationLens {

    /// Teleport-home probability for the restart walk: the GENIUSLOCUS_ENGINEERING_COOKBOOK
    /// § 7.4 default. Fixed, so results are reproducible (C-Det).
    private static let restartProb = 0.15

    /// Free-associate from `seedDrawerID` over `wing`'s tunnel graph: walk
    /// `walkLength` steps with restart and return the top `k` most-activated
    /// drawers (strongest first). The seed and the tunnel endpoints are
    /// matched up to letter case. The walk's random seed is the seed text as
    /// given. A seed absent from the graph yields no associations. A
    /// recall-tunnels failure propagates.
    public static func run(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        wing: String,
        seedDrawerID: String,
        walkLength: Int,
        k: Int
    ) async throws -> [Association] {
        try await run(reads: kit, handle: handle, wing: wing, seedDrawerID: seedDrawerID, walkLength: walkLength, k: k)
    }

    /// Walk the tunnel graph of a wing from a seed drawer through the supplied reads.
    static func run(
        reads: some RecipeEstateReads,
        handle: EstateHandle,
        wing: String,
        seedDrawerID: String,
        walkLength: Int,
        k: Int
    ) async throws -> [Association] {
        let tunnels = try await reads.recallTunnels(handle, wing: wing, includingRestricted: false)

        // Edges: drawer-to-drawer tunnels only. An absent endpoint is dropped.
        let edges: [(String, String)] = tunnels.compactMap { t in
            guard let a = t.sourceDrawerId, let b = t.targetDrawerId else { return nil }
            return (a, b)
        }

        // Node set, sorted so index assignment is deterministic. A node is a drawer
        // id up to letter case (`LocusID.key`). Tunnels can hold either case, and ARIA
        // passes the seed lowercase (LOCUSKIT_SPEC § ID binding). Each node reports
        // its smallest stored spelling.
        var stored = [String: String]()
        for (a, b) in edges {
            for id in [a, b] {
                let key = LocusID.key(id)
                if let held = stored[key], held <= id { continue }
                stored[key] = id
            }
        }
        let nodes = stored.keys.sorted()

        guard let seedIdx = nodes.firstIndex(of: LocusID.key(seedDrawerID)) else {
            return []
        }

        // Directed adjacency: each tunnel is one unit-weight out-edge.
        var index = [String: Int]()
        for (i, n) in nodes.enumerated() { index[n] = i }
        var adjacency: [[(node: Int, weight: Double)]] =
            Array(repeating: [], count: nodes.count)
        for (a, b) in edges {
            adjacency[index[LocusID.key(a)]!].append((node: index[LocusID.key(b)]!, weight: 1.0))
        }

        // Walk seed from the seed id. Deterministic, with no clock.
        let rngSeed = FNV.hash64(seedDrawerID)
        let activated = NeuronKit.spreadingActivation(
            adjacency: adjacency, seed: seedIdx, walkLength: walkLength,
            restartProb: restartProb, rngSeed: rngSeed, k: k)

        return activated.map {
            Association(drawerID: stored[nodes[$0.node]]!, activation: $0.activation)
        }
    }
}
