// LatticeAddressPayload.swift
//
// Codable payload for the moot-mgr loopback HTTP read-API (MOOT_MGR_SPEC §13, Routes).
// Metadata only: no rung/memory content is projected onto a read payload.

import Foundation

/// One active lattice address and the number of drawers anchored to it.
///
/// CONTENT-SAFETY INVARIANT: only the classification code (a decimal string
/// from the FDC/MDCC taxonomy), its human-readable heading label (from the
/// bundled FDCFrame.json taxonomy — not from any estate content), and a
/// drawer count cross this surface. No drawer content is included.
public struct LatticeAddressPayload: Codable, Sendable, Equatable {
    /// The UDC/MDCC classification code, e.g. "540", "006.6".
    public let code: String
    /// The FDC frame heading label for this code (e.g. "Chemistry", "Computer
    /// graphics"). Nil when the code is not in the bundled frame (e.g. an MDCC
    /// code not yet in the FDC frame) or when LatticeLib is unavailable.
    public let label: String?
    /// Number of live (non-tombstoned) drawers anchored to this code.
    public let count: Int

    public init(code: String, label: String?, count: Int) {
        self.code = code
        self.label = label
        self.count = count
    }
}
