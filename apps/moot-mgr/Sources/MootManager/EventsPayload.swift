// EventsPayload.swift
//
// Codable payload for the moot-mgr loopback HTTP read-API (MOOT_MGR_SPEC §13, Routes).
// Metadata only: no rung/memory content is projected onto a read payload.

import Foundation

/// Envelope for the non-streaming GET /api/events response.
public struct EventsPayload: Codable, Sendable, Equatable {
    /// Recent events, newest first.
    public let events: [EventPayload]

    public init(events: [EventPayload]) {
        self.events = events
    }
}
