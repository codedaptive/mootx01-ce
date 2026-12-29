// Tournament.swift
//
// The tournament orchestration layer. It sits on top of the branch
// benchmark: `runTournament` benchmarks a set of COW branches, applies the
// zero-silent-loss disqualification gate, ranks the survivors by a combined
// benchmark score, and surfaces an advisory winner. It produces no new
// substrate writes and never promotes a branch.
//
// SCORING MODEL. Survivors (after the C-13 disqualification gate) are
// ranked by `recallOverlap * meanReciprocalRank`, both read from each
// branch's `BenchmarkReport`.
//
// INVARIANT I-16 (never auto-promote) holds here:
// `runTournament` performs zero substrate writes and never calls any
// branch-promotion verb (promotion lives on the GeniusLocusKit verb
// surface as `glkPromoteBranch`, which this file neither imports nor
// calls). `winner` is advisory only.
//
// DETERMINISM: `evaluatedAt` and `interval` arrive as parameters and
// are passed straight through; this file never reads the wall clock. Tie
// breaks resolve on a stable key (branch identifier string) so output
// is reproducible across runs.

import Foundation
import GeniusLocusKit

// MARK: - Tournament orchestration (I-16, benchmark-derived model)

public extension NeuronKit {

    /// Benchmark a set of branches, disqualify those with silent
    /// migration loss, rank the survivors, and surface an advisory
    /// winner.
    ///
    /// Algorithm, in order:
    /// 1. Benchmark each branch against `baseline` (B-7).
    /// 2. Zero-silent-loss gate, BEFORE ranking: a branch whose report
    ///    has a non-empty `notFoundInBranch` is disqualified and is
    ///    neither scored nor ranked (invariant C-13).
    /// 3. Score each survivor by `recallOverlap * meanReciprocalRank`.
    /// 4. Rank survivors descending by that product, ties broken by
    ///    ascending branch identifier string for reproducibility.
    /// 5. The advisory `winner` is the top survivor (`nil` if none).
    ///
    /// INVARIANT I-16 (never auto-promote): this function performs ZERO
    /// substrate writes and never calls a branch-promotion verb. Its
    /// only substrate touch is the read-only `benchmark(...)` call,
    /// which itself drives only `BranchHandle.recall(_:now:)` (the C-13
    /// read-only corollary). Promotion lives on the GeniusLocusKit verb
    /// surface (`glkPromoteBranch`), which this file neither imports nor
    /// calls; there is nothing on `BranchHandle` to promote with.
    /// `winner` is advisory only.
    ///
    /// - Parameters:
    ///   - branches: the branches to evaluate. An empty set yields a
    ///     report with `nil` winner and empty `ranking`/`disqualified`.
    ///   - baseline: the external origin corpus every branch is scored
    ///     against (`benchmark`'s `against:` argument).
    ///   - queries: optional explicit query override forwarded to
    ///     `benchmark`; when empty, the corpus's own
    ///     `asRecallFrames()` is used. Defaults to empty to mirror
    ///     `benchmark(...)`.
    ///   - evaluatedAt: evaluation instant. Forwarded to `benchmark`'s
    ///     `now:` so every branch is scored at the same deterministic
    ///     instant, and recorded on the report. Supplied so the
    ///     tournament is deterministic and testable.
    ///   - interval: evaluation interval, recorded on the report.
    /// - Returns: a `TournamentReport`.
    static func runTournament(
        branches: [any BranchHandle],
        against baseline: ExternalCorpus,
        queries: [RecallFrame] = [],
        evaluatedAt: Date,
        interval: DateInterval
    ) async throws -> TournamentReport {
        // Score each branch with the read-only benchmark. Order
        // is preserved so the deterministic tie-break in rankTournament
        // has a stable input. benchmark()'s evaluation instant is
        // labelled `now:` and passed to every `recall(_:now:)`; the tournament's
        // `evaluatedAt` is forwarded there.
        var scored: [(branch: any BranchHandle, report: BenchmarkReport)] = []
        scored.reserveCapacity(branches.count)
        for branch in branches {
            let report = try await benchmark(
                branch: branch,
                against: baseline,
                queries: queries,
                now: evaluatedAt
            )
            scored.append((branch: branch, report: report))
        }
        return rankTournament(scored: scored, evaluatedAt: evaluatedAt, interval: interval)
    }
}
