// GraphBridgePayload.swift
//
// Codable payload for the moot-mgr loopback HTTP read-API (MOOT_MGR_SPEC §13, Routes).
// Metadata only: no rung/memory content is projected onto a read payload.

import Foundation

public struct GraphBridgePayload: Codable, Sendable, Equatable {
    public let level: String
    public let sourceKey: String
    public let targetKey: String
    public let edgeType: String
    public let weight: Double
    public let edgeCount: Int
}
