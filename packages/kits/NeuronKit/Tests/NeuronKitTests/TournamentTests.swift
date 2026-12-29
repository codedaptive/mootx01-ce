import Testing
import Foundation
import LocusKit
import GeniusLocusKit
@testable import NeuronKit

/// Tournament scoring, gate, ranking, and I-16 tests.
///
/// - Gate, multi-branch ranking, tie-break and all-disqualified cases use
///   `NeuronKit.rankTournament` with controlled `BenchmarkReport` values
///   and fake handles carrying fixed branch IDs.
/// - Single-branch survival and the I-16 read-only property use the public
///   `runTournament` and real `benchmark` with scripted recall results.
///   Empty input exercises `runTournament` without any branch recall.
@Suite("Tournament scoring, gate, ranking, and I-16")
struct TournamentTests {

    // MARK: - Deterministic time inputs (never the wall clock)

    /// Fixed evaluation instant for every test — the determinism rule:
    /// `evaluatedAt`/`interval` are inputs, never read from the clock.
    private let fixedNow = Date(timeIntervalSince1970: 1_700_000_000)
    private var fixedInterval: DateInterval {
        DateInterval(start: fixedNow, duration: 60)
    }

    // MARK: - Branch / report fixtures

    /// Fixed IDs start out of order so a tie must sort rather than preserve input.
    private func fakeBranches(_ count: Int) -> [FakeBranchHandle] {
        [UInt8(3), 1, 2].prefix(count).map {
            FakeBranchHandle(branchID: UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, $0)))
        }
    }

    /// Build a fabricated `BenchmarkReport` with controlled ranking
    /// inputs. `recallPrecision` and `newInBranch` are not read by the
    /// ranking core; they carry mirror/empty values so the fixture is a
    /// well-formed report.
    private func makeReport(
        branchID: BranchID,
        overlap: Float,
        mrr: Float,
        notFound: [String] = []
    ) -> BenchmarkReport {
        BenchmarkReport(
            branchID: branchID,
            queryCount: 3,
            recallOverlap: overlap,
            recallPrecision: overlap,
            meanReciprocalRank: mrr,
            notFoundInBranch: notFound,
            newInBranch: [],
            evaluatedAt: fixedNow
        )
    }

    /// Each corpus query recalls its corresponding drawer at rank one.
    private func cleanBranch() -> (FakeBranchHandle, ExternalCorpus) {
        let drawers = ["alpha", "bravo", "charlie"].map {
            FakeBranchHandle.drawer(id: "nk-tour-\($0)-id", content: "nk-tour-\($0)-concept", now: fixedNow)
        }
        return (
            FakeBranchHandle(drawers: drawers, recallResults: drawers.map { (query: $0.content, result: [$0]) }),
            ExternalCorpus(name: "clean", entries: drawers.map {
                ExternalEntry(id: $0.id, content: $0.content, tags: [])
            })
        )
    }

    @Test("disqualification gate excludes a silent-loss branch")
    func disqualificationGateExcludesSilentLossBranch() async throws {
        let branch = fakeBranches(1)[0]
        let report = makeReport(branchID: branch.branchID, overlap: 0.9, mrr: 0.9, notFound: ["lost-concept"])

        let result = NeuronKit.rankTournament(
            scored: [(branch: branch, report: report)],
            evaluatedAt: fixedNow,
            interval: fixedInterval
        )

        #expect(result.disqualified.count == 1)
        #expect(result.disqualified.first?.reason == .silentLoss(notFoundCount: 1))
        #expect(result.disqualified.first?.branch.branchID == branch.branchID)
        // Disqualified branch is absent from ranking and is not the winner.
        #expect(result.ranking.isEmpty)
        #expect(result.winner == nil)
    }

    @Test("a zero-silent-loss branch survives and is ranked")
    func zeroSilentLossBranchSurvivesAndRanks() async throws {
        // The real benchmark sees every expected ID at rank one.
        let (branch, corpus) = cleanBranch()

        let result = try await NeuronKit.runTournament(
            branches: [branch],
            against: corpus,
            evaluatedAt: fixedNow,
            interval: fixedInterval
        )

        #expect(result.disqualified.isEmpty)
        #expect(result.ranking.count == 1)
        #expect(result.ranking.first?.branch.branchID == branch.branchID)
        #expect(result.ranking.first?.report.notFoundInBranch.isEmpty ?? false)
        #expect(result.winner?.branch.branchID == branch.branchID)
    }

    @Test("survivors rank descending by combined score")
    func rankingIsDescendingByCombinedScore() async throws {
        let branches = fakeBranches(3)
        let high = branches[0]   // 1.0 * 1.0 = 1.00
        let mid = branches[1]    // 0.8 * 0.5 = 0.40
        let low = branches[2]    // 0.6 * 0.5 = 0.30

        // Supplied out of score order to prove the core sorts.
        let scored: [(branch: any BranchHandle, report: BenchmarkReport)] = [
            (branch: mid, report: makeReport(branchID: mid.branchID, overlap: 0.8, mrr: 0.5)),
            (branch: high, report: makeReport(branchID: high.branchID, overlap: 1.0, mrr: 1.0)),
            (branch: low, report: makeReport(branchID: low.branchID, overlap: 0.6, mrr: 0.5)),
        ]

        let result = NeuronKit.rankTournament(scored: scored, evaluatedAt: fixedNow, interval: fixedInterval)

        #expect(result.ranking.map { $0.branch.branchID } == [high.branchID, mid.branchID, low.branchID])
        // Scores are strictly descending.
        #expect(result.ranking[0].combinedScore > result.ranking[1].combinedScore)
        #expect(result.ranking[1].combinedScore > result.ranking[2].combinedScore)
        #expect(result.winner?.branch.branchID == result.ranking.first?.branch.branchID)
        #expect(result.winner?.branch.branchID == high.branchID)
    }

    @Test("ties break on branch identifier, deterministically")
    func tieBreakIsStableAndDeterministic() async throws {
        let branches = fakeBranches(2)
        // Equal combined scores (1.0 * 1.0 each) force the tie-break path.
        let scored: [(branch: any BranchHandle, report: BenchmarkReport)] = [
            (branch: branches[0], report: makeReport(branchID: branches[0].branchID, overlap: 1.0, mrr: 1.0)),
            (branch: branches[1], report: makeReport(branchID: branches[1].branchID, overlap: 1.0, mrr: 1.0)),
        ]
        // Expected order is ascending branchID string, independent of
        // input order.
        let expectedOrder = branches
            .sorted { $0.branchID.uuidString < $1.branchID.uuidString }
            .map { $0.branchID }

        let firstRun = NeuronKit.rankTournament(scored: scored, evaluatedAt: fixedNow, interval: fixedInterval)
        let secondRun = NeuronKit.rankTournament(scored: scored, evaluatedAt: fixedNow, interval: fixedInterval)

        #expect(firstRun.ranking.map { $0.branch.branchID } == expectedOrder)
        #expect(firstRun == secondRun)
    }

    @Test("every branch disqualified yields no winner")
    func allDisqualifiedYieldsNoWinner() async throws {
        let branches = fakeBranches(2)
        let scored: [(branch: any BranchHandle, report: BenchmarkReport)] = [
            (branch: branches[0], report: makeReport(branchID: branches[0].branchID, overlap: 0.5, mrr: 0.5, notFound: ["x"])),
            (branch: branches[1], report: makeReport(branchID: branches[1].branchID, overlap: 0.5, mrr: 0.5, notFound: ["y", "z"])),
        ]

        let result = NeuronKit.rankTournament(scored: scored, evaluatedAt: fixedNow, interval: fixedInterval)

        #expect(result.winner == nil)
        #expect(result.ranking.isEmpty)
        #expect(result.disqualified.count == 2)
        #expect(result.disqualified[1].reason == .silentLoss(notFoundCount: 2))
    }

    @Test("empty input yields an empty advisory report")
    func emptyInputYieldsEmptyReport() async throws {
        // No branches → benchmark is never called; the corpus is inert.
        let corpus = ExternalCorpus(name: "empty-input", entries: [
            ExternalEntry(id: "c1", content: "alpha", tags: []),
        ])

        let result = try await NeuronKit.runTournament(
            branches: [],
            against: corpus,
            evaluatedAt: fixedNow,
            interval: fixedInterval
        )

        #expect(result.winner == nil)
        #expect(result.ranking.isEmpty)
        #expect(result.disqualified.isEmpty)
        #expect(result.evaluatedAt == fixedNow)
        #expect(result.interval == fixedInterval)
    }

    @Test("I-16 — the tournament is advisory and mutates nothing")
    func tournamentIsAdvisoryAndPerformsNoMutation() async throws {
        // I-16: a winner is advisory. Capture is counted, other branch
        // operations throw, and the stored drawers must remain unchanged.
        let (branch, corpus) = cleanBranch()

        let statusBefore = branch.status
        let drawersBefore = branch.drawers
        let countBefore = drawersBefore.count

        _ = try await NeuronKit.runTournament(
            branches: [branch],
            against: corpus,
            evaluatedAt: fixedNow,
            interval: fixedInterval
        )

        #expect(branch.status == statusBefore,
            "runTournament must not transition branch status — winner is advisory (I-16)")
        #expect(branch.status == .active)
        let countAfter = branch.drawers.count
        #expect(countBefore == countAfter,
            "runTournament must issue no write verbs — branch drawer count must be unchanged")
        #expect(branch.captureCount == 0)
        #expect(branch.drawers == drawersBefore)
    }
}
