// unionBestRequest.swift
//
// Shared by the degradation suites (unit and integration) that need the standard
// unionBest request; search for `unionBestRequest(` for the current users.

import LocusKit
import GeniusLocusKit

/// Build a standard unionBest request for degradation tests.
///
/// `scoring` defaults to `.rrf` for the forced-failure tests (which assert a
/// specific failure stage is present and tolerate the now-surfaced
/// `unionBest.rrf` scoring fallback alongside it). Happy-path tests pass
/// `.matrixAware` — the genuinely-implemented weighted pipeline, which records
/// no scoring fallback — so an empty `degradedStages` is the correct baseline.
public func unionBestRequest(
    queryText: String? = "cosmos galaxy recall probe",
    scoring: GLKRecallScoring = .rrf
) -> GLKRecallRequest {
    GLKRecallRequest(
        frame: RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .structured,
            ordering: .byEventTimeDesc
        ),
        mode: .unionBest,
        scoring: scoring,
        limit: 5,
        fallback: .failClosed,
        queryText: queryText,
        origin: .internal
    )
}
