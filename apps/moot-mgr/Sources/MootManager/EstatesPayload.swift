// EstatesPayload.swift
//
// Codable payload for the moot-mgr loopback HTTP read-API (MOOT_MGR_SPEC §13, Routes).
// Metadata only: no rung/memory content is projected onto a read payload.

import Foundation

/// Envelope for GET /api/estates.
///
/// Two sections: the event-derived rollups (`estates` — every estate the host
/// has SEEN in the stats stream, including externally self-reporting ones) and
/// the admin section (`admin` — the union of local and daemon-hosted estates,
/// carrying their kind/backend/mount-state and optional duty state, MOOT_MGR INTERFACE §6).
/// The route returns nil only when neither admin source is available.
public struct EstatesPayload: Codable, Sendable, Equatable {
    /// Per-estate event rollups, sorted by id for stable output.
    public let estates: [EstatePayload]
    /// The manager supplies the daemon section (nil if unavailable); the HTTP
    /// route unions it with local rows, taking whole daemon rows on UUID matches.
    public let admin: EstateAdminPayload?

    public init(estates: [EstatePayload], admin: EstateAdminPayload? = nil) {
        self.estates = estates
        self.admin = admin
    }
}
