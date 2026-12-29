// corpusOnlyRequest.swift
// The standard corpusOnly recall request for the degradation suites
// (RecallDirectorDegradationTests and its sibling suites).

import LocusKit
@testable import GeniusLocusKit

/// Build a standard corpusOnly request for degradation tests.
func corpusOnlyRequest(
    queryText: String = "cosmos galaxy recall probe"
) -> GLKRecallRequest {
    GLKRecallRequest(
        frame: RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .structured,
            ordering: .byEventTimeDesc
        ),
        mode: .corpusOnly,
        scoring: .rrf,
        limit: 5,
        fallback: .failClosed,
        queryText: queryText,
        origin: .internal
    )
}
