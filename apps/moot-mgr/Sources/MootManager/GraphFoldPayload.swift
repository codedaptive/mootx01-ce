// GraphFoldPayload.swift
//
// Codable payload for the moot-mgr loopback HTTP read-API (MOOT_MGR_SPEC §13, Routes).
// Metadata only: no rung/memory content is projected onto a read payload.

import Foundation

public struct GraphFoldPayload: Codable, Sendable, Equatable {
    public let stableKey: String
    public let communityKey: String
    public let code: String?
    public let label: String?
    public let size: Int
    public let x: Double
    public let y: Double
    public let z: Double
    public let representativeIds: [String]
}
