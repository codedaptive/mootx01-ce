// DutyBatchStepTests.swift
//
// DutyBatchStep (DutyBatchStep.swift): each batch, census and queue step's
// failure is the estate failure "duty <wire name>: [<label>: ]<error>",
// matching Rust's `duty_failure`; a cancellation passes through unchanged;
// `run` rethrows the wrapped error.

import Testing
@testable import GeniusLocusKit

private struct DiskFull: Error, CustomStringConvertible {
    var description: String { "disk full" }
}

@Suite("Duty batch step: a step's failure names the duty and the step")
struct DutyBatchStepTests {
    @Test("failure wraps the error with the duty's wire name and the step's label", arguments: [
        (DutyBatchStep.spanEncodeBatch, GeniusLocusKitError.underlyingEstateFailure(reason: "duty span-encode: disk full")),
        (.spanDebt, .underlyingEstateFailure(reason: "duty span-encode: span debt: disk full")),
        (.centroidRebuild, .underlyingEstateFailure(reason: "duty span-encode: centroid rebuild: disk full")),
        (.factsBackfill, .underlyingEstateFailure(reason: "duty facts-backfill: disk full")),
        (.roomTopics, .underlyingEstateFailure(reason: "duty room-topics: room topics: disk full")),
        (.latticeBatch, .underlyingEstateFailure(reason: "duty lattice-score: lattice batch: disk full")),
        (.wingLexicon, .underlyingEstateFailure(reason: "duty wing-lexicon: wing lexicon: disk full")),
        (.retrainBasis, .underlyingEstateFailure(reason: "duty retrain-basis: disk full")),
        (.debtCount(.spanEncode), .underlyingEstateFailure(reason: "duty span-encode: debt count: disk full")),
        (.debtCount(.subjectBackfill), .underlyingEstateFailure(reason: "duty subject-backfill: debt count: disk full")),
        (.centroidDebt, .underlyingEstateFailure(reason: "duty span-encode: centroid debt: disk full")),
        (.upgradeDebt, .underlyingEstateFailure(reason: "duty fact-extraction: upgrade debt: disk full")),
        (.roomTopicDebt, .underlyingEstateFailure(reason: "duty room-topics: room topic debt: disk full")),
        (.latticeDebt, .underlyingEstateFailure(reason: "duty lattice-score: lattice debt: disk full")),
        (.latticeUpgradeDebt, .underlyingEstateFailure(reason: "duty lattice-score: lattice upgrade debt: disk full")),
        (.wingLexiconDebt, .underlyingEstateFailure(reason: "duty wing-lexicon: wing lexicon debt: disk full")),
        (.retrainDebt, .underlyingEstateFailure(reason: "duty retrain-basis: retrain debt: disk full")),
        (.rootRebuildDebt, .underlyingEstateFailure(reason: "duty root-rebuild: root rebuild debt: disk full")),
        (.pendingCount(.chestRebin), .underlyingEstateFailure(reason: "duty chest-rebin: pending count: disk full")),
        (.payload(.anomalySweep), .underlyingEstateFailure(reason: "duty anomaly-sweep: payload: disk full")),
        (.send(.factExtraction), .underlyingEstateFailure(reason: "duty fact-extraction: send: disk full")),
        (.drain(.factsBackfill), .underlyingEstateFailure(reason: "duty facts-backfill: drain: disk full")),
    ])
    func failureText(step: DutyBatchStep, expected: GeniusLocusKitError) {
        #expect(step.failure(DiskFull()) as? GeniusLocusKitError == expected)
    }

    @Test("a GeniusLocusKitError is wrapped too, by its description")
    func wrapsKitError() {
        let inner = GeniusLocusKitError.underlyingEstateFailure(reason: "disk full")
        #expect(DutyBatchStep.factsBackfill.failure(inner) as? GeniusLocusKitError
            == .underlyingEstateFailure(reason: "duty facts-backfill: underlying LocusKit.Estate failure: disk full"))
    }

    @Test("a cancellation is returned unchanged")
    func cancellationPassesThrough() {
        #expect(DutyBatchStep.spanDebt.failure(CancellationError()) is CancellationError)
    }

    @Test("run rethrows the body's error wrapped as the step's failure")
    func runWraps() async {
        await #expect(throws: GeniusLocusKitError.underlyingEstateFailure(reason: "duty lattice-score: lattice batch: disk full")) {
            try await DutyBatchStep.latticeBatch.run { throw DiskFull() }
        }
    }
}
