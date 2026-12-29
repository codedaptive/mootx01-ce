// hybridRequest.swift
// The standard hybrid recall request for the degradation suites
// (RecallDirectorDegradationTests and its sibling suites).

import LocusKit
@testable import GeniusLocusKit

/// Build a standard hybrid request for degradation tests.
func hybridRequest(
    queryText: String = "cosmos galaxy recall probe"
) -> GLKRecallRequest {
    GLKRecallRequest(
        frame: RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .structured,
            ordering: .byEventTimeDesc
        ),
        mode: .hybrid,
        scoring: .rrf,
        limit: 5,
        fallback: .failClosed,
        queryText: queryText,
        origin: .internal
    )
}
