// FloatLaneEmptyQueryTests.swift
//
// Float-lane empty-query and zero-limit guards; they take no lock. The other
// float-lane outcome checks of this target are in FloatLaneOutcomeTests.swift.
//
// The exclusive telemetry captures of the same guards live in the same-named file in
// CorpusKitTelemetryCaptureTests, which runs in a separate test process.

import CorpusKitTestSupport
import Foundation
import Testing
@testable import CorpusKit
@testable import CorpusKitWholeRecordDense
import SynapseKit
import EngramLib

// MARK: - Helpers

/// Creates a fresh SQLite-backed Corpus with the default deterministic
/// provider. Deterministic embedFloat succeeds; an empty corpus produces
/// unavailableNoFloatRows rather than provider opt-out.
private func makeDeterministicCorpus() async throws -> Corpus {
    let storage = try makeScratchStorage()
    return try await Corpus(storage: storage, model: .deterministic)
}

// MARK: - §2 Empty query / zero limit

@Suite("§2 FloatLaneOutcome — empty query", .serialized, .scratchDirectory)
struct FloatLaneEmptyQueryTests {

    /// Empty query must produce .emptyQuery with no telemetry regardless of
    /// monitoring state.
    @Test("empty query string produces .emptyQuery outcome")
    func emptyQueryString() async throws {
        let corpus = try await makeDeterministicCorpus()
        let outcome = await corpus.floatNearest(query: "", limit: 10)

        if case .emptyQuery = outcome {
            // Expected — pass.
        } else {
            Issue.record("expected .emptyQuery for empty query string, got \(outcome)")
        }
    }

    /// Zero limit must produce .emptyQuery.
    @Test("zero limit produces .emptyQuery outcome")
    func zeroLimit() async throws {
        let corpus = try await makeDeterministicCorpus()
        let outcome = await corpus.floatNearest(query: "something", limit: 0)

        if case .emptyQuery = outcome {
            // Expected — pass.
        } else {
            Issue.record("expected .emptyQuery for limit=0, got \(outcome)")
        }
    }
}
