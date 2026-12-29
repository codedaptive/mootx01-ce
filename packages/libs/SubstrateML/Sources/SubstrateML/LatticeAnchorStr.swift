// LatticeAnchorStr.swift
//
// Part of lattice distance; the overview is in LatticeDistance.swift.

import Foundation
import SubstrateTypes

// MARK: - Anchor type (mirrors Verbs.swift; redeclared for
// standalone readability)

public struct LatticeAnchorStr: Hashable, Sendable {
    /// UDC code as a string of digits and dots, e.g., "004.42".
    public let udc: String
    /// Wikidata Q-ID as a positive integer, or 0 for null.
    public let qid: UInt64

    public init(udc: String, qid: UInt64 = 0) {
        self.udc = udc
        self.qid = qid
    }
}
