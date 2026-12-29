import Testing
import Foundation
import LocusKit
import GeniusLocusKit
@testable import NeuronKit

private let captureNow = Date(timeIntervalSince1970: 1_700_000_000)

/// Migration-benchmark tests.
///
/// Covers (peer-file mirror): BenchmarkAlgorithm.swift through scripted
/// BranchHandle recall.
///
/// Covers scripted benchmark scoring, including the C-13 migration-loss
/// invariant and its read-only corollary. The live-estate case
/// `deriveBranchStampsSnapshotRowsWithGivenNow` (BranchOps.swift) is in
/// Tests/Integration/NeuronKitIntegrationTests/BranchBenchmarkTests.swift.
/// GLK_COW_01_BranchTests.swift and GLK's rust/src/branches.rs tests cover
/// derivation, lineage depth, promote-to-won and merging requested drawers.
/// GLK_COW_02_DisqualifyTests.swift tests discarded-promotion refusal; Rust's
/// br6_discard_and_not_tracked_guard tests untracked-promotion refusal.
/// GeniusLocusKit's GLKNeuronUncoveredTests.swift tests the won and untracked
/// promote and merge refusals; its rust/tests/glk_branch_drain_uncovered.rs tests
/// the Rust won-promotion, won-merge and untracked-merge refusals (Rust untracked
/// promotion: br6 above).
/// ExternalCorpus JSON-decode coverage lives in VaultKit's
/// ExchangeAdapterTests (data-movement privacy tiers).
///
/// Benchmark fixtures script each query's ranked drawers
/// and correlate their IDs with the origin corpus to model migration
/// fidelity without substrate setup.
@Suite("Branch ops + migration benchmark")
struct BranchBenchmarkTests {

    // MARK: - Test 5: benchmark on a lossless branch — overlap 1.0, no loss

    @Test("benchmark on a lossless branch — overlap 1.0, no loss")
    func benchmarkLosslessBranchHasFullOverlapAndNoLoss() async throws {
        let a = FakeBranchHandle.drawer(id: "t6-a", content: "t6-alpha-concept", now: captureNow)
        let b = FakeBranchHandle.drawer(id: "t6-b", content: "t6-bravo-concept", now: captureNow)
        let c = FakeBranchHandle.drawer(id: "t6-c", content: "t6-charlie-concept", now: captureNow)
        let branch = FakeBranchHandle(drawers: [a, b, c], recallResults: [
            (query: a.content, result: [a]),
            (query: b.content, result: [b]),
            (query: c.content, result: [c]),
        ])

        let corpus = ExternalCorpus(name: "t6", entries: [
            ExternalEntry(id: a.id, content: a.content, tags: []),
            ExternalEntry(id: b.id, content: b.content, tags: []),
            ExternalEntry(id: c.id, content: c.content, tags: []),
        ])

        let recallNow = Date(timeIntervalSince1970: 1_700_000_500)
        let report = try await NeuronKit.benchmark(
            branch: branch, against: corpus, now: recallNow
        )
        #expect(abs(report.recallOverlap - 1.0) <= 1e-6)
        #expect(report.notFoundInBranch.isEmpty)
        #expect(branch.recalledAt == [recallNow, recallNow, recallNow])
    }

    // MARK: - Test 6: C-13 — a missing concept surfaces in notFoundInBranch

    @Test("C-13 — a missing concept surfaces in notFoundInBranch")
    func benchmarkMissingConceptIsZeroToleranceLoss() async throws {
        let a = FakeBranchHandle.drawer(id: "t7-a", content: "t7-alpha-concept", now: captureNow)
        let b = FakeBranchHandle.drawer(id: "t7-b", content: "t7-bravo-concept", now: captureNow)
        let missingContent = "t7-charlie-concept"
        let branch = FakeBranchHandle(drawers: [a, b], recallResults: [
            (query: a.content, result: [a]),
            (query: b.content, result: [b]),
            (query: missingContent, result: []),
        ])

        // The charlie query returns no drawer: silent migration loss C-13 must catch.
        let missingID = "t7-missing-charlie-id"
        let corpus = ExternalCorpus(name: "t7", entries: [
            ExternalEntry(id: a.id, content: a.content, tags: []),
            ExternalEntry(id: b.id, content: b.content, tags: []),
            ExternalEntry(id: missingID, content: missingContent, tags: []),
        ])

        let report = try await NeuronKit.benchmark(
            branch: branch, against: corpus, now: Date(timeIntervalSince1970: 1_700_000_000)
        )
        #expect(report.notFoundInBranch.count == 1)
        #expect(report.notFoundInBranch.first == missingID)
        #expect(report.recallOverlap < 1.0)
    }

    // MARK: - Test 7: newInBranch — a branch drawer absent from the origin

    @Test("newInBranch — a branch drawer absent from the origin")
    func benchmarkReportsNewInBranch() async throws {
        // Recall is scripted to return both drawers; only `base` is in the corpus.
        let base = FakeBranchHandle.drawer(id: "t8-base", content: "t8-shared", now: captureNow)
        let extra = FakeBranchHandle.drawer(id: "t8-extra", content: "t8-shared extra", now: captureNow)
        let branch = FakeBranchHandle(drawers: [base, extra], recallResults: [
            (query: base.content, result: [extra, base]),
        ])

        let corpus = ExternalCorpus(name: "t8", entries: [
            ExternalEntry(id: base.id, content: base.content, tags: []),
        ])

        let report = try await NeuronKit.benchmark(
            branch: branch, against: corpus, now: Date(timeIntervalSince1970: 1_700_000_000)
        )
        // `extra` matches the "t8-shared" query but is not an expected
        // concept, so it is reported as new-in-branch.
        #expect(report.newInBranch.contains(extra.id))
    }

    // MARK: - Test 8: every metric field is finite and in [0, 1]

    @Test("every metric field is finite and in [0, 1]")
    func benchmarkMetricsAreFiniteAndBounded() async throws {
        let a = FakeBranchHandle.drawer(id: "t9-a", content: "t9-alpha-concept", now: captureNow)
        let b = FakeBranchHandle.drawer(id: "t9-b", content: "t9-bravo-concept", now: captureNow)
        let branch = FakeBranchHandle(drawers: [a, b], recallResults: [
            (query: a.content, result: [a]),
            (query: b.content, result: [b]),
        ])

        let corpus = ExternalCorpus(name: "t9", entries: [
            ExternalEntry(id: a.id, content: a.content, tags: []),
            ExternalEntry(id: b.id, content: b.content, tags: []),
        ])

        let report = try await NeuronKit.benchmark(
            branch: branch, against: corpus, now: Date(timeIntervalSince1970: 1_700_000_000)
        )
        #expect(report.queryCount == 2)
        for metric in [report.recallOverlap, report.recallPrecision, report.meanReciprocalRank] {
            #expect(metric.isFinite)
            #expect(metric >= 0.0)
            #expect(metric <= 1.0)
        }
    }

    // MARK: - Test 9: C-13 corollary — benchmark is read-only

    @Test("C-13 corollary — benchmark is read-only")
    func benchmarkIsReadOnly() async throws {
        let a = FakeBranchHandle.drawer(id: "t10-row-a", content: "t10-alpha-concept", now: captureNow)
        let b = FakeBranchHandle.drawer(id: "t10-row-b", content: "t10-bravo-concept", now: captureNow)
        let branch = FakeBranchHandle(drawers: [a, b], recallResults: [
            (query: a.content, result: [a]),
            (query: b.content, result: [b]),
        ])

        let corpus = ExternalCorpus(name: "t10", entries: [
            ExternalEntry(id: "t10-a", content: a.content, tags: []),
            ExternalEntry(id: "t10-b", content: b.content, tags: []),
        ])

        let drawersBefore = branch.drawers
        let countBefore = drawersBefore.count
        _ = try await NeuronKit.benchmark(
            branch: branch, against: corpus, now: Date(timeIntervalSince1970: 1_700_000_000)
        )
        let countAfter = branch.drawers.count
        #expect(countBefore == countAfter,
            "benchmark must issue no write verbs — branch drawer count must be unchanged")
        #expect(branch.captureCount == 0)
        #expect(branch.drawers == drawersBefore)
    }
}
