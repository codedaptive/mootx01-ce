import SubstrateML

// Spreading activation — free association from a seed (SPEC § 7.1). Surfaces
// SubstrateML's gated random-walk-with-restart: wander from the seed, and the
// fraction of steps spent on each other node IS its activation — how strongly
// the seed reaches it. The transitive companion to Keystones (global
// centrality) and Constellation (clusters). Deterministic for a fixed rngSeed
// (B-5). Owns no math (I-17).

/// One node's activation: the fraction of walk steps that landed on it, in
/// `[0, 1]`. Higher = more strongly associated with the seed.
public struct Activation: Sendable, Equatable, Codable {
    public let node: Int
    public let activation: Double
    public init(node: Int, activation: Double) {
        self.node = node
        self.activation = activation
    }
}

extension NeuronKit {
    /// Walk `walkLength` steps from `seed` over `adjacency` (`adjacency[i]` =
    /// node `i`'s weighted out-edges), teleporting home with probability
    /// `restartProb`, and return the top `k` nodes by visit frequency —
    /// descending, ties by ascending node index. The seed is excluded
    /// (association is what the seed reaches, not the seed). An out-of-range
    /// seed, a zero-length walk, `k <= 0`, or `restartProb` outside `[0, 1)`
    /// yields nothing (C-16). Invalid edges (an out-of-range neighbour, or a
    /// weight that is NaN, infinite or negative) are dropped and the walk runs
    /// over the valid edges.
    public static func spreadingActivation(adjacency: [[(node: Int, weight: Double)]],
                                           seed: Int, walkLength: Int, restartProb: Double,
                                           rngSeed: UInt64, k: Int) -> [Activation] {
        // restartProb is forwarded to RandomWalks.walk, whose precondition
        // aborts for anything outside [0, 1). Validate at this public boundary
        // rather than trap: the substrate is the trusted layer, the lens is the
        // untrusted-caller edge.
        guard adjacency.indices.contains(seed), walkLength > 0, k > 0,
              restartProb >= 0.0, restartProb < 1.0 else { return [] }

        // The gated walk consumes `(neighbor, weight)` tuples; the lens surface
        // names the field `node`. RandomWalks.walk preconditions every neighbor
        // into [0, n) and every weight finite and >= 0, so either kind of bad
        // edge from a caller would abort the process. Relabel and drop both
        // kinds; every valid edge is kept, in its order.
        let n = adjacency.count
        let walkGraph: SubstrateML.RandomWalks.Adjacency =
            adjacency.map { (row: [(node: Int, weight: Double)]) -> [(neighbor: Int, weight: Double)] in
                row.compactMap { (edge: (node: Int, weight: Double)) -> (neighbor: Int, weight: Double)? in
                    guard edge.node >= 0 && edge.node < n else { return nil }
                    guard edge.weight.isFinite, edge.weight >= 0.0 else { return nil }
                    return (neighbor: edge.node, weight: edge.weight)
                }
            }

        let visits = SubstrateML.RandomWalks.walk(
            adjacency: walkGraph, start: seed, length: walkLength,
            restartProb: restartProb, seed: rngSeed)

        // Visit frequency, normalised to a fraction of the walk.
        var visitCount = [Int: Int]()
        for node in visits where node != seed { visitCount[node, default: 0] += 1 }
        let steps = Double(walkLength)

        let activations: [Activation] = visitCount.map { (entry: (key: Int, value: Int)) -> Activation in
            Activation(node: entry.key, activation: Double(entry.value) / steps)
        }
        let ranked: [Activation] = activations.sorted { (lhs: Activation, rhs: Activation) -> Bool in
            if lhs.activation == rhs.activation {
                return lhs.node < rhs.node          // ties: ascending node index
            }
            return lhs.activation > rhs.activation  // primary: descending activation
        }
        return Array(ranked.prefix(k))
    }
}
