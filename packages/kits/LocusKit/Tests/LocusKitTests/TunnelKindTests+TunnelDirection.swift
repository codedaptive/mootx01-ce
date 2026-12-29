// TunnelKindTests+TunnelDirection.swift
// Tests for TunnelDirection: its raw values and Codable conformance.

import Foundation
import Testing
@testable import LocusKit

extension TunnelKindTests {

    // MARK: - TunnelDirection (spec § 5.6)

    @Test("TunnelDirection raw values match spec § 5.6")
    func tunnelDirectionRawValues() {
        #expect(TunnelDirection.directional.rawValue == 0)
        #expect(TunnelDirection.bidirectional.rawValue == 1)
        #expect(TunnelDirection.symmetric.rawValue == 2)
        #expect(TunnelDirection.hub.rawValue == 3)
    }

    // MARK: - Codable conformance

    @Test("TunnelDirection is Codable")
    func tunnelDirectionCodable() throws {
        let data = try JSONEncoder().encode(TunnelDirection.bidirectional)
        let decoded = try JSONDecoder().decode(TunnelDirection.self, from: data)
        #expect(decoded == .bidirectional)
    }
}
