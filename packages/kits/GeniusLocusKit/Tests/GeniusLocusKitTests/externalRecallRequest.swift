// externalRecallRequest.swift
// The external-origin locusOnly recall request the DreamingQueueTests suite uses
// to drive the dreaming enqueue.

@testable import GeniusLocusKit

/// Build a GLKRecallRequest for the external ARIA boundary (origin: .external).
/// This is the path moot_memory_search uses — the production enqueue seam.
func externalRecallRequest(limit: Int = 50) -> GLKRecallRequest {
    GLKRecallRequest(
        frame: RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .structured,
            limit: limit,
            ordering: .byEventTimeDesc
        ),
        mode: .locusOnly,
        scoring: .raw,
        limit: limit,
        fallback: .failClosed,
        origin: .external
    )
}
