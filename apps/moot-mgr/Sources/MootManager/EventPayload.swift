// EventPayload.swift
//
// Codable payload for the moot-mgr loopback HTTP read-API (MOOT_MGR_SPEC §13, Routes).
// Metadata only: no rung/memory content is projected onto a read payload.

import Foundation

// MARK: - EventPayload (GET /api/events)

/// One recorded event row, projected for the Activity view / SSE stream
/// (MOOT_MGR SPEC §13, /api/events). Metadata only — no rung content.
public struct EventPayload: Codable, Sendable, Equatable {
    /// ISO-8601 UTC timestamp.
    public let ts: String
    /// EventKind raw string: "capture" or "think".
    public let kind: String
    /// NounType ordinal from SubstrateTypes.
    public let nounType: Int
    /// Estate identifier string.
    public let estate: String
    /// Consumer dropbox identifier (the source layer/process).
    public let dropbox: String
    /// The estate row UUID string this event touched (`EventRow.rowIDStr`), or
    /// nil when the emitter supplied none. A UUID only — content-safe (the
    /// drawer-id wire contract); lets the dashboard correlate activity rows with
    /// topology nodes.
    public let drawerId: String?

    public init(ts: String, kind: String, nounType: Int, estate: String, dropbox: String,
                drawerId: String?) {
        self.ts = ts
        self.kind = kind
        self.nounType = nounType
        self.estate = estate
        self.dropbox = dropbox
        self.drawerId = drawerId
    }

    /// Custom encode so `drawerId` is always present on the wire — an explicit
    /// JSON null when nil (the wire contract pins null, never an absent key
    /// or empty string). Decoding stays synthesized (tolerates absent keys).
    public func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        try c.encode(ts, forKey: .ts)
        try c.encode(kind, forKey: .kind)
        try c.encode(nounType, forKey: .nounType)
        try c.encode(estate, forKey: .estate)
        try c.encode(dropbox, forKey: .dropbox)
        try c.encode(drawerId, forKey: .drawerId)  // Optional encodes nil as null.
    }
}
