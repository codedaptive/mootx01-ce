// ConnectedRecall — the `recall_connected` recipe: multi-hop retrieval by
// graph diffusion over the estate's connection structure.
//
// WHY THIS RECIPE EXISTS: similarity search (vector + keyword) measures
// local geometric distance to the QUESTION, so it finds the first hop of a
// multi-hop question and reliably misses the second. The answer turn often
// shares no words with the question (measured: the LoCoMo multi-hop
// category sits near the floor for every similarity-only strategy). The
// structural fix is to seed a random walk with restart (Monte Carlo
// personalized PageRank: SubstrateML.RandomWalks, seeded, bit-reproducible)
// at the top similarity hits. The walk diffuses through the estate's
// CONNECTION graph to reach bridge-linked memories, and its visit ranking
// is fused with the anchor ranking.
//
// THE GRAPH: tunnels are high-confidence edges (obvious plus human-validated).
// Dream-produced Association rows are PENDING-review candidate edges that
// await human review. recall_connected walks both: a pending association is
// still structure worth traversing when a question needs a bridge.
//
//   Association-edge confidence discount (~0.975): recorded, NOT applied.
//   walkWithRestart samples neighbors uniformly (unweighted adjacency), and
//   a 2–3% edge preference is below the resolution of a bounded Monte Carlo
//   visit count, so expressing it would be false precision. If measurement
//   shows pending edges misleading the walk, the discount belongs in a
//   weighted walkWithRestart variant (SubstrateML change, conformance-gated),
//   not in ad-hoc post-scaling.
//
// COST MODEL: this recipe is the expensive path. The cheap paths
// (moot_memory_search, recall_precise, recall_shaped) answer frequent easy
// questions. The caller (an AI selecting among the recall roster, or a
// harness strategy) escalates to recall_connected for the hard, infrequent
// bridge question. Escalation triggers stay caller-side, so the recipe is a
// pure deterministic function of its inputs.
//
// Boundary discipline: substrate reads go through GLK verbs only
// (scored recall request, recallTunnels, recallAssociations, hydrate);
// the walk math is SubstrateML's; this recipe sequences.

import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML
import SubstrateTypes

public enum ConnectedRecall {

    /// Default number of anchor hits that seed the diffusion.
    public static let defaultSeeds = 3
    /// Default walk length per seed. Bounded by the same ceiling
    /// ExploratoryRecall enforces.
    public static let defaultSteps = 4_000
    /// Default restart probability (the PPR α). 0.15 is the classic
    /// PageRank teleport value: long enough excursions to cross one or two
    /// bridges, frequent enough restarts to stay anchored to the seeds.
    public static let defaultRestart: Float32 = 0.15
    /// Walk-length ceiling. Same value as `ExploratoryRecall.maxWalkSteps`.
    static let maxWalkSteps = 50_000

    /// Runs connected recall: scored anchor grab → multi-seed walk with
    /// restart over tunnels ∪ associations → RRF fusion → hydrated matches.
    /// Deterministic for fixed inputs: the walk RNG seeds derive from the
    /// seed drawer ids (FNV-64), never a clock. `now` is the caller's instant:
    /// the anchor GLK recall runs at it; GLK uses it for the lanes, the fetch
    /// window and the trace stamps.
    public static func run(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        query: String,
        wing: String,
        filter: LocusKit.Filter,
        limit: Int,
        seeds: Int = defaultSeeds,
        steps: Int = defaultSteps,
        restartProbability: Float32 = defaultRestart,
        now: Date
    ) async throws -> [ConnectedMatch] {
        try await run(reads: kit, handle: handle, query: query, wing: wing, filter: filter,
                      limit: limit, seeds: seeds, steps: steps, restartProbability: restartProbability,
                      now: now)
    }
}
