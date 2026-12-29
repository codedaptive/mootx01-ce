// NeuronKit+RankTournament.swift
//
// The ranking step of `NeuronKit.runTournament` (Tournament.swift).

import Foundation
import GeniusLocusKit

public extension NeuronKit {
    /// The pure, deterministic gate-plus-ranking core that
    /// `runTournament` composes after collecting each branch's report.
    ///
    /// Separated from the benchmark I/O on purpose: the benchmark
    /// compares corpus IDs against per-branch minted drawer IDs, so a
    /// single shared corpus can yield a non-disqualified report for at
    /// most one branch. Multi-branch ranking and tie-break behaviour is
    /// therefore exercised by feeding this function fabricated
    /// `BenchmarkReport` fixtures (via its public initializer), while the
    /// real-benchmark wiring is exercised end-to-end through
    /// `runTournament`. This helper never reads the wall clock and
    /// performs no substrate touch.
    ///
    /// - Parameters:
    ///   - scored: each branch paired with its benchmark report, in the
    ///     order branches were supplied.
    ///   - evaluatedAt: evaluation instant, recorded verbatim.
    ///   - interval: evaluation interval, recorded verbatim.
    /// - Returns: the assembled `TournamentReport`.
    internal static func rankTournament(
        scored: [(branch: any BranchHandle, report: BenchmarkReport)],
        evaluatedAt: Date,
        interval: DateInterval
    ) -> TournamentReport {
        var ranking: [BranchScore] = []
        var disqualified: [DisqualifiedBranch] = []
        for pair in scored {
            // Zero-silent-loss gate, applied BEFORE ranking: any branch
            // whose benchmark found at least one missing concept is
            // disqualified, retained with its reason, and never scored
            // or ranked (C-13).
            let notFoundCount = pair.report.notFoundInBranch.count
            if notFoundCount > 0 {
                disqualified.append(DisqualifiedBranch(
                    branch: pair.branch,
                    reason: .silentLoss(notFoundCount: notFoundCount),
                    report: pair.report
                ))
                continue
            }
            // Combined score is the benchmark-derived product described in the
            // header of Tournament.swift.
            let combined = pair.report.recallOverlap * pair.report.meanReciprocalRank
            ranking.append(BranchScore(
                branch: pair.branch,
                report: pair.report,
                combinedScore: combined
            ))
        }
        // Descending by combined score; equal scores break by ascending
        // branch identifier string so the ordering is reproducible.
        ranking.sort { lhs, rhs in
            if lhs.combinedScore != rhs.combinedScore {
                return lhs.combinedScore > rhs.combinedScore
            }
            return lhs.branch.branchID.uuidString < rhs.branch.branchID.uuidString
        }
        return TournamentReport(
            winner: ranking.first,
            ranking: ranking,
            disqualified: disqualified,
            evaluatedAt: evaluatedAt,
            interval: interval
        )
    }
}
