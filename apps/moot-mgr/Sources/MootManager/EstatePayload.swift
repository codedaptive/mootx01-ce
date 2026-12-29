// EstatePayload.swift
//
// Codable payload for the moot-mgr loopback HTTP read-API (MOOT_MGR_SPEC §13, Routes).
// Metadata only: no rung/memory content is projected onto a read payload.

import Foundation

// MARK: - EstatePayload (GET /api/estates)

/// One estate's rollup (MOOT_MGR SPEC §13, /api/estates).
///
/// Estate attribution is an event-level field (metric samples carry a dropbox
/// id but no estate id), so the per-estate rollup is
/// event-derived: event count and the newest event timestamp for that estate.
/// The `queue` field is populated from queue.* and locuskit.gate.* metric
/// samples when available; nil when no samples exist.
///
/// `contentCounts` is always nil today: no payload builder sets it (see
/// `ContentCountsPayload`), so the Resources tab renders "n/a" for nil fields rather than omitting the row.
public struct EstatePayload: Codable, Sendable, Equatable {
    /// Estate identifier string.
    public let id: String
    /// Number of event samples attributed to this estate.
    public let eventCount: Int
    /// ISO-8601 UTC timestamp of the most-recent event for this estate, or nil
    /// if (impossibly) none — present whenever eventCount > 0.
    public let lastEventTs: String?
    /// Queue backpressure snapshot for this estate, or nil when no queue metric
    /// samples have been received yet.
    public let queue: QueueStats?
    /// Per-noun content counts for the Resources tab. nil for externally-observed
    /// estates or when the admin plane hasn't materialised the estate.
    public let contentCounts: ContentCountsPayload?

    public init(
        id: String,
        eventCount: Int,
        lastEventTs: String?,
        queue: QueueStats? = nil,
        contentCounts: ContentCountsPayload? = nil
    ) {
        self.id = id
        self.eventCount = eventCount
        self.lastEventTs = lastEventTs
        self.queue = queue
        self.contentCounts = contentCounts
    }
}
