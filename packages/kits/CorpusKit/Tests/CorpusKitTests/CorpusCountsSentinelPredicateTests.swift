// CorpusCountsSentinelPredicateTests.swift
//
// Self-check of the invalidated-counts sentinel predicate. The test asserts:
//   - CorpusProviderCountsStore.invalidatedCountsSentinel is empty Data, the
//     value the counts migration writes as TypedValue.blob(Data()).
//   - CorpusProviderCountsStore.isInvalidatedCounts(_:) returns true for that
//     sentinel and false for any non-empty byte sequence.
//
// The sentinel's format is pinned here, so a change to it (for example a
// magic header prefix) fails this test and needs a deliberate, reviewed decision.
//
// Both symbols are production API. If either is absent, this file does not
// compile, which is the expected failure for a missing symbol.

import Foundation
import Testing

@testable import CorpusKit

// ---- Test suite ------------------------------------------------------------

@Suite("CorpusCountsSentinelPredicate")
struct CorpusCountsSentinelPredicateTests {

    // MARK: - Sentinel predicate self-check

    /// The sentinel predicate is consistent with the migration's write pattern.
    ///
    /// Pins the sentinel format so a future change (e.g. a 4-byte magic header)
    /// requires a deliberate, reviewed decision and cannot happen silently. The
    /// sentinel is empty Data; isInvalidatedCounts accepts it and rejects any
    /// non-empty input.
    ///
    /// Fails to compile while invalidatedCountsSentinel or isInvalidatedCounts is
    /// absent from the production source.
    ///
    /// With both symbols present, every assertion in the test passes.
    @Test("T5: sentinel predicate is consistent with the migration's write contract")
    func t5SentinelPredicateIsConsistent() {
        // The sentinel is empty Data -- migration writes TypedValue.blob(Data()).
        #expect(
            CorpusProviderCountsStore.invalidatedCountsSentinel.isEmpty,
            "invalidatedCountsSentinel must be empty Data, matching the migration's write")

        #expect(
            CorpusProviderCountsStore.isInvalidatedCounts(
                CorpusProviderCountsStore.invalidatedCountsSentinel),
            "isInvalidatedCounts(invalidatedCountsSentinel) must return true")

        // A one-byte slice is NOT the sentinel: non-empty means real data.
        #expect(
            !CorpusProviderCountsStore.isInvalidatedCounts(Data([0])),
            "isInvalidatedCounts must return false for any non-empty byte sequence")

        // A realistic magic header prefix is NOT the sentinel.
        #expect(
            !CorpusProviderCountsStore.isInvalidatedCounts(Data("RICT1".utf8)),
            "isInvalidatedCounts must return false for a non-empty blob")
    }
}
