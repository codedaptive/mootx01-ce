// LatticeSnapshotPayload.swift
//
// Codable payload for the moot-mgr loopback HTTP read-API (MOOT_MGR_SPEC §13, Routes).
// Metadata only: no rung/memory content is projected onto a read payload.

import Foundation

// MARK: - LatticeSnapshotPayload (GET /api/lattice)

/// The lattice address snapshot returned by `GET /api/lattice`.
///
/// CONTENT-SAFETY INVARIANT: only classification metadata and counts — never
/// estate content or rung text.
public struct LatticeSnapshotPayload: Codable, Sendable, Equatable {
    /// Active lattice addresses, sorted by count descending.
    public let addresses: [LatticeAddressPayload]
    /// True when ARIA_MCP was unreachable and the address list is empty.
    public let pending: Bool

    public init(addresses: [LatticeAddressPayload], pending: Bool) {
        self.addresses = addresses
        self.pending = pending
    }
}
