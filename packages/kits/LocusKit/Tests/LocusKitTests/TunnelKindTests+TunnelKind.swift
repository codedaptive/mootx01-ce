// TunnelKindTests+TunnelKind.swift
// Tests for TunnelKind: its raw values, unknown raws and Codable round trip.

import Foundation
import Testing
@testable import LocusKit

extension TunnelKindTests {

    // MARK: - TunnelKind raw values (spec Appendix A)

    @Test("TunnelKind raw values match spec Appendix A")
    func tunnelKindRawValues() {
        #expect(TunnelKind.supersedes.rawValue == 0)
        #expect(TunnelKind.references.rawValue == 1)
        #expect(TunnelKind.blocks.rawValue == 2)
        #expect(TunnelKind.validates.rawValue == 3)
        #expect(TunnelKind.contradicts.rawValue == 4)
        #expect(TunnelKind.derivesFrom.rawValue == 5)
        #expect(TunnelKind.covers.rawValue == 6)
        #expect(TunnelKind.elaborates.rawValue == 7)
        #expect(TunnelKind.respondsTo.rawValue == 8)
        #expect(TunnelKind.parent.rawValue == 9)
    }

    @Test("TunnelKind unrecognised raw value returns nil")
    func tunnelKindUnknownRawIsNil() {
        #expect(TunnelKind(rawValue: 10) == nil)
        #expect(TunnelKind(rawValue: -1) == nil)
    }

    @Test("TunnelKind round-trips through Codable")
    func tunnelKindCodableRoundTrip() throws {
        let original = TunnelKind.derivesFrom
        let data = try JSONEncoder().encode(original)
        let decoded = try JSONDecoder().decode(TunnelKind.self, from: data)
        #expect(decoded == original)
    }
}
