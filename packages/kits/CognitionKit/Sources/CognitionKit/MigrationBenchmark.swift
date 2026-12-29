// MigrationBenchmark.swift
//
// A conscious comparison recipe: given an origin corpus and N candidate
// migration plans, derive one COW branch per plan, populate each branch
// per its plan's parameters, benchmark each branch's recall fidelity
// against the origin (zero-silent-loss gate, C-13), rank the survivors,
// and surface an advisory winner. Promotion and discard are separate,
// explicitly confirmed calls (spec B-3, I-4): `run` never promotes and never
// discards. It marks the branch of each plan the C-13 gate disqualifies, with
// the typed reason (C-5). A marked branch stays active and cannot be promoted;
// `confirmDiscard` releases it.
//
// ── Two realities shape this recipe ──
//
// 1. ID correlation. `NeuronKit.benchmark` compares the `Drawer.id`
//    values recalled from a branch against the `ExternalEntry.id`
//    values of the corpus it is scored against (an identity compare).
//    `BranchHandle.capture` mints a fresh `Drawer.id` per row
//    (CaptureFrame has no id field), so a branch benchmarked against the
//    raw origin corpus reports total loss. The recipe records each minted
//    `Drawer.id` and builds a per-branch corpus whose `ExternalEntry.id`
//    equals that id, so the benchmark measures real recall fidelity.
//
// 2. Why not `runTournament`. It benchmarks every branch against ONE
//    shared baseline corpus. Each branch mints its own ids (reality 1), so
//    one shared corpus can id-correlate to at most one branch
//    (Tournament.swift's header documents this). The recipe benchmarks
//    each branch against its own corpus via `NeuronKit.benchmark`, applies
//    the C-13 gate per branch, and ranks survivors by the same product
//    `runTournament` uses (`recallOverlap × meanReciprocalRank`). The
//    metrics are NeuronKit's; the recipe only gates and orders (spec C-4).
//
// ── Intentional benchmark contract ──
// The benchmark recall path is LocusKit content-match (BM25/substring) via
// `asRecallFrames()`, not the vector lane. This is deliberate: the benchmark
// measures whether a plan preserves content recallability, independent of
// embedding-space ranking. The plan parameters that vary between candidates
// (room, lattice anchor, embedding model) do not affect content-match recall.
// Two non-lossy plans therefore score identically, and the ranking
// tie-breaks deterministically by plan name. Differential ranking by vector
// score is a separate recipe concern.
//
// Boundary discipline (B-1/B-2): the recipe holds no substrate state.
// Branch derivation, capture, benchmark, promote, and discard all flow
// through NeuronKit / the GLK branch verbs.

import Foundation
import GeniusLocusKit
import IntellectusLib
import LocusKit
import NeuronKit

/// Compare candidate migration plans by branch recall fidelity.
public struct MigrationBenchmark: Recipe {

    /// Recipe input: the origin corpus, the candidate plans, and the caller's
    /// `now`.
    public struct Input: Sendable {
        public let origin: ExternalCorpus
        public let plans: [MigrationPlan]
        /// Caller-supplied timestamp. It stamps the recipe-run telemetry `ts`
        /// (epoch seconds), every benchmark's `evaluatedAt`, and branch row
        /// filing times. Derived snapshot copies keep their source `eventTime`.
        /// The recipe reads no clock.
        public let now: Date

        /// Build the input from the origin corpus, the candidate plans, and
        /// the caller's `now`.
        public init(origin: ExternalCorpus, plans: [MigrationPlan], now: Date) {
            self.origin = origin
            self.plans = plans
            self.now = now
        }
    }

    /// Recipe output: per-plan benchmark reports, the comparison summary,
    /// and the live branch handles keyed by plan name (so the gated
    /// `confirmPromotion` and `confirmDiscard` steps can act on them). `run`
    /// never promotes or discards (B-3, I-4).
    public struct Output: Sendable {
        public let benchmarkReports: [BenchmarkReport]
        public let comparisonReport: MigrationComparisonReport
        /// Live branch handles for every plan, keyed by plan name.
        /// Carried so the caller can confirm promotion of the winner, and
        /// discard of the disqualified branches, in a second explicit step.
        public let branchesByPlan: [String: any BranchHandle]

        public init(
            benchmarkReports: [BenchmarkReport],
            comparisonReport: MigrationComparisonReport,
            branchesByPlan: [String: any BranchHandle]
        ) {
            self.benchmarkReports = benchmarkReports
            self.comparisonReport = comparisonReport
            self.branchesByPlan = branchesByPlan
        }
    }

    public init() {}

    /// The branch derivation `run` calls once per plan. It exists for tests
    /// (S-379), which set it through `@testable import` to run the recipe
    /// without an open estate; production never sets it, so it stays
    /// `NeuronKit.deriveBranch`.
    var deriveBranchHook: RecipeHooks.DeriveBranch = RecipeHooks.productionDeriveBranch

    /// The promotion both `confirmPromotion` forms call. It exists for tests
    /// (S-379), which set it through `@testable import`; production never sets
    /// it, so it stays `NeuronKit.promoteBranch`.
    var promoteBranchHook: RecipeHooks.PromoteBranch = RecipeHooks.productionPromoteBranch

    /// DoS bounds on attacker-influenceable input. Each plan derives a COW
    /// branch (recall + copy of all parent rows, retained in the kit
    /// registry), and each origin entry is captured into every branch.
    /// Unbounded plans would mean a burst of heavy work and O(plans) retained
    /// branches. Unbounded entries would mean O(plans × entries) captures. The
    /// MCP decoders cap these too, but enforcing here protects every caller of
    /// the recipe. The ceilings are far above a real migration's plan count and
    /// corpus size.
    public static let maxPlans = 20
    public static let maxOriginEntries = 5000

    /// Bounded concurrency for the per-plan fan-out. Each task is heavy
    /// (branch derivation = registry mutation + full row copy; captures =
    /// actor-serialized writes; benchmark = recall scan), so an unbounded
    /// task-per-plan burst is a resource spike even under maxPlans. A small
    /// sliding window keeps peak concurrency bounded.
    public static let maxPlanConcurrency = 4

    public let name = "migration_benchmark"
    public let version = "1.0.0"
    public let description =
        "Derive one branch per migration plan, benchmark each branch's recall fidelity against the origin (zero-silent-loss gate), and rank survivors."

    /// Sequences branch derivation, benchmarking, and promotion (in the
    /// confirm step). `runTournament` is not used; see the file header.
    public let requiredCapabilities: [NeuronKitCapability] = [
        .deriveBranch, .benchmark, .promoteBranch,
    ]
}
