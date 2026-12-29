// MigrationOrchestrationTests.swift
//
// Conformance fixtures for the portable migration orchestration. These
// exact inputs, the recorded CALL SEQUENCE, and the assembled report are
// mirrored by the Rust version's `migration_orchestration` tests
// (CognitionKit/rust/src/migration_orchestration/tests.rs) — both versions run the
// identical logic over an identical deterministic fake and must agree.
//
// SHARED FIXTURES (keep in lockstep with the Rust tests):
//   SEAM-1 clean, two plans -> full sequence, both survive, tie -> winner
//          "flat" (alphabetical), rankings [flat, nested]
//   SEAM-2 one empty-content origin entry -> dropped (never captured),
//          plan disqualified with lost ["blank"]
//   SEAM-3 benchmark marks one entry unrecallable -> disqualified with
//          lost [minted id "drawer-branch-p-1"]
//
// The fake mints DETERMINISTIC ids: branch -> "branch-<plan>", drawer ->
// "drawer-<branchID>-<captureIndex>". The Rust fake mints the same.
// Over 150 lines: one suite's tests; the small-files rule starts a new test file past 300 lines.

import Testing
import Foundation
@testable import CognitionKit

/// Deterministic in-memory substrate. Records every call so the test can
/// assert the exact orchestration sequence, not just the final report.
private final class FakeSubstrate: RecipeSubstrate {
    /// Ordered log of every substrate call. Formats (identical in Rust):
    ///   "derive:<plan>"
    ///   "capture:<branchID>:<content>"
    ///   "benchmark:<branchID>"
    private(set) var calls: [String] = []

    /// Ordered log of every `disqualifyBranch` call. It is kept apart from
    /// `calls` so the SEAM sequences stay the derive/capture/benchmark record.
    /// Format (identical in Rust): "disqualify:<branchID>:<reason>".
    private(set) var disqualifications: [String] = []

    /// Contents the benchmark treats as unrecallable (drives the
    /// benchmark-loss path). Matched on the captured entry's content.
    private let unrecallable: Set<String>

    /// Branch ids whose every capture is reported unrecallable. This is a
    /// plan-scoped loss: it disqualifies that plan and no other, which the
    /// content-matched `unrecallable` set cannot do.
    private let losingBranches: Set<String>

    /// Per-branch capture counter, for deterministic minted ids.
    private var captureCount: [String: Int] = [:]

    init(unrecallable: Set<String> = [], losingBranches: Set<String> = []) {
        self.unrecallable = unrecallable
        self.losingBranches = losingBranches
    }

    func deriveBranch(planName: String) -> String {
        calls.append("derive:\(planName)")
        return "branch-\(planName)"
    }

    func capture(
        branchID: String, content: String, room: String,
        latticeCode: String, embeddingModelID: String, sensitivity: Int
    ) -> String {
        let n = captureCount[branchID, default: 0]
        captureCount[branchID] = n + 1
        calls.append("capture:\(branchID):\(content)")
        return "drawer-\(branchID)-\(n)"
    }

    func benchmark(
        branchID: String, corpus: [MigrationOrchestration.CorpusEntry]
    ) -> MigrationOrchestration.BenchmarkOutcome {
        calls.append("benchmark:\(branchID)")
        let notFound = corpus.filter {
            unrecallable.contains($0.content) || losingBranches.contains(branchID)
        }.map(\.id)
        let total = corpus.count
        let found = total - notFound.count
        let overlap: Float = total == 0 ? 0 : Float(found) / Float(total)
        let mrr: Float = found == 0 ? 0 : 1.0
        return MigrationOrchestration.BenchmarkOutcome(
            recallOverlap: overlap, meanReciprocalRank: mrr, notFound: notFound)
    }

    func disqualifyBranch(branchID: String, reason: String) {
        disqualifications.append("disqualify:\(branchID):\(reason)")
    }
}

@Suite("MigrationOrchestrationTests")
struct MigrationOrchestrationTests {

    private func plan(_ name: String, _ room: String, _ code: String)
        -> MigrationOrchestration.PlanInput {
        MigrationOrchestration.PlanInput(
            name: name, room: room, latticeCode: code,
            embeddingModelID: "test-v1", sensitivity: 0)
    }

    // SEAM-1 — clean, two plans: full sequence + tie-break ranking
    @Test("SEAM-1 clean two plans")
    func seam1CleanTwoPlans() throws {
        let fake = FakeSubstrate()
        let origin = [
            MigrationOrchestration.OriginEntry(id: "a", content: "alpha"),
            MigrationOrchestration.OriginEntry(id: "b", content: "beta"),
        ]
        let report = try MigrationOrchestration.run(
            substrate: fake,
            plans: [plan("flat", "r1", "000"), plan("nested", "r2", "100")],
            origin: origin)

        // Exact call sequence — the heart of the orchestration gate.
        #expect(fake.calls == [
            "derive:flat",
            "capture:branch-flat:alpha",
            "capture:branch-flat:beta",
            "benchmark:branch-flat",
            "derive:nested",
            "capture:branch-nested:alpha",
            "capture:branch-nested:beta",
            "benchmark:branch-nested",
        ])

        // Both clean → both survive; equal scores → alphabetical.
        #expect(report.disqualified.isEmpty)
        #expect(report.rankings.map(\.name) == ["flat", "nested"])
        #expect(report.winner == "flat")
        // Per-plan branch ids threaded through.
        #expect(report.planResults.map(\.branchID) == ["branch-flat", "branch-nested"])
        #expect(report.planResults.first?.recallOverlap == 1.0)
    }

    // SEAM-2 — empty-content entry dropped (never captured) → disqualified
    @Test("SEAM-2 empty content dropped")
    func seam2EmptyContentDropped() throws {
        let fake = FakeSubstrate()
        let origin = [
            MigrationOrchestration.OriginEntry(id: "good", content: "valid"),
            MigrationOrchestration.OriginEntry(id: "blank", content: "   "),
        ]
        let report = try MigrationOrchestration.run(
            substrate: fake, plans: [plan("only", "r1", "000")], origin: origin)

        // The blank entry is NOT captured.
        #expect(fake.calls == [
            "derive:only",
            "capture:branch-only:valid",
            "benchmark:branch-only",
        ])
        #expect(report.rankings.isEmpty)
        #expect(report.winner == nil)
        #expect(report.disqualified.map(\.name) == ["only"])
        #expect(report.disqualified.first?.lostConcepts == ["blank"])
    }

    // SEAM-3 — benchmark marks one captured entry unrecallable
    @Test("SEAM-3 benchmark not found")
    func seam3BenchmarkNotFound() throws {
        let fake = FakeSubstrate(unrecallable: ["beta"])
        let origin = [
            MigrationOrchestration.OriginEntry(id: "a", content: "alpha"),
            MigrationOrchestration.OriginEntry(id: "b", content: "beta"),
        ]
        let report = try MigrationOrchestration.run(
            substrate: fake, plans: [plan("p", "r1", "000")], origin: origin)

        #expect(fake.calls == [
            "derive:p",
            "capture:branch-p:alpha",
            "capture:branch-p:beta",
            "benchmark:branch-p",
        ])
        // "beta" was captured second → minted id "drawer-branch-p-1",
        // reported not-found → plan disqualified on that minted id.
        #expect(report.rankings.isEmpty)
        #expect(report.disqualified.map(\.name) == ["p"])
        #expect(report.disqualified.first?.lostConcepts == ["drawer-branch-p-1"])
    }

    // Guards mirror the production run().
    @Test("empty plans throws")
    func emptyPlansThrows() {
        let fake = FakeSubstrate()
        #expect(throws: RecipeError.insufficientBranches(minimum: 1, provided: 0)) {
            try MigrationOrchestration.run(substrate: fake, plans: [], origin: [])
        }
        // No substrate calls made before the guard.
        #expect(fake.calls.isEmpty)
    }

    @Test("duplicate plan name throws")
    func duplicatePlanNameThrows() {
        let fake = FakeSubstrate()
        #expect(throws: RecipeError.duplicatePlanName("dup")) {
            try MigrationOrchestration.run(
                substrate: fake,
                plans: [plan("dup", "r1", "000"), plan("dup", "r2", "100")],
                origin: [MigrationOrchestration.OriginEntry(id: "a", content: "x")])
        }
        #expect(fake.calls.isEmpty)
    }

    // run marks exactly the disqualified plans, each with the shared
    // reason text. A survivor's branch is never marked.
    @Test("run disqualifies exactly the losing plans, with the literal reason")
    func runDisqualifiesExactlyTheLosingPlans() throws {
        let fake = FakeSubstrate(losingBranches: ["branch-sealed"])
        let origin = [
            MigrationOrchestration.OriginEntry(id: "a", content: "alpha"),
            MigrationOrchestration.OriginEntry(id: "b", content: "beta"),
        ]
        let report = try MigrationOrchestration.run(
            substrate: fake,
            plans: [plan("flat", "r1", "000"), plan("sealed", "r2", "100")],
            origin: origin)

        #expect(report.disqualified.map(\.name) == ["sealed"])
        #expect(report.rankings.map(\.name) == ["flat"])
        #expect(fake.disqualifications == [
            "disqualify:branch-sealed:silentConceptLoss: lost 2 concept(s): drawer-branch-sealed-0, drawer-branch-sealed-1",
        ])
    }

    // Reason vectors: the shared pure function, byte-identical to Rust.
    @Test("disqualification reason formats the lost ids")
    func disqualificationReasonFormatsLostConcepts() {
        #expect(MigrationOrchestration.disqualificationReason(lostConcepts: ["c2", "c9"])
            == "silentConceptLoss: lost 2 concept(s): c2, c9")
        #expect(MigrationOrchestration.disqualificationReason(lostConcepts: ["x"])
            == "silentConceptLoss: lost 1 concept(s): x")
    }

    @Test("core disqualified entry exposes the same reason")
    func coreDisqualifiedEntryExposesReason() throws {
        let report = try MigrationOrchestration.run(
            substrate: FakeSubstrate(),
            plans: [plan("only", "r1", "000")],
            origin: [
                MigrationOrchestration.OriginEntry(id: "good", content: "valid"),
                MigrationOrchestration.OriginEntry(id: "blank", content: "   "),
            ])
        #expect(report.disqualified.first?.reason == "silentConceptLoss: lost 1 concept(s): blank")
    }

    @Test("clean run never disqualifies a branch")
    func cleanRunNeverDisqualifies() throws {
        let fake = FakeSubstrate()
        _ = try MigrationOrchestration.run(
            substrate: fake,
            plans: [plan("flat", "r1", "000"), plan("nested", "r2", "100")],
            origin: [
                MigrationOrchestration.OriginEntry(id: "a", content: "alpha"),
                MigrationOrchestration.OriginEntry(id: "b", content: "beta"),
            ])
        #expect(fake.disqualifications.isEmpty)
    }
}
