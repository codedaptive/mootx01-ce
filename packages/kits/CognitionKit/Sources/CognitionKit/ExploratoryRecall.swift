// ExploratoryRecall.swift
//
// ExploratoryRecall: the `recall_exploratory` recipe (GENIUSLOCUS_ENGINEERING_COOKBOOK § 7.4).
//
// Runs a random walk with restart from a seed drawer over a wing's
// drawer-to-drawer tunnel graph, aggregating visit counts in RowId
// space. Returns the most-visited drawers in descending visit-frequency
// order, excluding the seed.
//
// `SubstrateTypes.RowId` is a typealias for `UUID`. Drawer ids are UUID
// strings, parsed into RowIds when the adjacency is built.
//
// Layer discipline (SPEC § 7 B-1/B-2, § 9 I-1/I-2):
//   - Estate read: one `reads.recallTunnels` call through the passed GLK
//     handle (I-2: no direct substrate access).
//   - Graph build: convert tunnel drawer-id strings to RowIds and build
//     the [RowId: [RowId]] adjacency. Deterministic, no math.
//   - Walk: one `RandomWalks.walkWithRestart` call. The engine owns all
//     walk math. The recipe shapes inputs and relabels outputs (I-1, B-1).
//
// Determinism (B-6): the walk's PRNG seed comes from the seed drawer id via
// FNV hash64, never from a wall clock. The same seed drawer and wing always
// produce the same ranking. Walk parameters (steps, restartProbability, k)
// are recipe inputs.
//
// Capability gate: `.exploratoryRecall` (SPEC B-5, I-3) is verified
// before any estate touch.

import Foundation
import GeniusLocusKit
import LocusKit
import SubstrateML
import SubstrateTypes

// MARK: - Recipe

/// Exploratory-recall recipe: walk with restart from a seed drawer over a
/// wing's tunnel graph and return the most-visited drawers.
///
/// The recipe gates on `exploratoryRecall`, reads the tunnel graph via GLK,
/// builds a RowId (`UUID`) adjacency from drawer ids, and delegates the walk
/// to `SubstrateML.RandomWalks.walkWithRestart`. The seed is excluded from
/// the ranked output, since it is the origin, not a result. A seed absent
/// from the tunnel graph yields an empty result.
///
/// Read-only (B-6, I-6): no write verb is issued.
public struct ExploratoryRecall: Recipe {

    public struct Input: Sendable {
        /// The wing whose drawer-to-drawer tunnel graph the walk explores.
        public let wing: String
        /// The seed drawer id (UUID string) from which the walk starts.
        public let seedDrawerID: String
        /// Number of walk steps (total visit budget).
        public let steps: Int
        /// Teleport-home probability per step. Must be in [0, 1).
        /// Defaults to the GENIUSLOCUS_ENGINEERING_COOKBOOK § 7.4 reference value (0.15).
        public let restartProbability: Float32
        /// Top-k drawer count to return. 0 = return all visited drawers
        /// except the seed.
        public let k: Int

        public init(
            wing: String,
            seedDrawerID: String,
            steps: Int,
            restartProbability: Float32 = Float32(RandomWalks.defaultRestartProb),
            k: Int = 10
        ) {
            self.wing = wing
            self.seedDrawerID = seedDrawerID
            self.steps = steps
            self.restartProbability = restartProbability
            self.k = k
        }
    }

    public struct Output: Sendable {
        /// Most-visited drawers in descending visit-count order, excluding
        /// the seed. The seed is the start of exploration, not a result.
        public let results: [ExploratoryResult]
        /// Total unique RowIds visited by the walk (including the seed).
        public let visitedCount: Int

        public init(results: [ExploratoryResult], visitedCount: Int) {
            self.results = results
            self.visitedCount = visitedCount
        }
    }

    public init() {}

    public let name = "recall_exploratory"
    public let version = "1.0.0"
    public let description =
        "Walk with restart from a seed drawer over a wing's tunnel graph and return the most-visited drawers ranked by visit frequency."

    /// Requires `exploratoryRecall`, which gates `RandomWalks.walkWithRestart`
    /// in SubstrateML (SPEC B-5, I-3).
    public let requiredCapabilities: [NeuronKitCapability] = [.exploratoryRecall]

    // Upper bound on walk steps. Work is O(steps), and past about 50k steps on a
    // realistic graph the visit counts gain little differentiation. Over-limit input
    // is clamped, not rejected, so large requests degrade instead of panicking.
    static let maxWalkSteps: Int = 50_000

    /// Gate capabilities and explore the tunnel graph of a wing.
    public func run(
        input: Input,
        estate: EstateHandle,
        kit: GeniusLocusKit
    ) async throws -> Output {
        try await run(input: input, estate: estate, reads: kit)
    }
}
