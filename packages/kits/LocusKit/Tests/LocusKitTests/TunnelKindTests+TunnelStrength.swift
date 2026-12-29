// TunnelKindTests+TunnelStrength.swift
// Tests for TunnelStrength: its scale-gapped raw values, ordering and Codable conformance.

import Foundation
import Testing
@testable import LocusKit

extension TunnelKindTests {

    // MARK: - TunnelStrength (spec § 5.6, scale-gapped)

    @Test("TunnelStrength raw values use scale-gapped encoding 0/2/4/6")
    func tunnelStrengthRawValues() {
        #expect(TunnelStrength.weak.rawValue == 0)
        #expect(TunnelStrength.normal.rawValue == 2)
        #expect(TunnelStrength.strong.rawValue == 4)
        #expect(TunnelStrength.loadBearing.rawValue == 6)
    }

    @Test("TunnelStrength scale-gap sentinels — 1 and 3 are nil")
    func tunnelStrengthScaleGapSentinels() {
        #expect(TunnelStrength(rawValue: 1) == nil)
        #expect(TunnelStrength(rawValue: 3) == nil)
    }

    @Test("TunnelStrength is Comparable in scale order")
    func tunnelStrengthOrdering() {
        #expect(TunnelStrength.weak < TunnelStrength.normal)
        #expect(TunnelStrength.normal < TunnelStrength.strong)
        #expect(TunnelStrength.strong < TunnelStrength.loadBearing)
    }

    // MARK: - Codable conformance

    @Test("TunnelStrength is Codable")
    func tunnelStrengthCodable() throws {
        let data = try JSONEncoder().encode(TunnelStrength.loadBearing)
        let decoded = try JSONDecoder().decode(TunnelStrength.self, from: data)
        #expect(decoded == .loadBearing)
    }
}
