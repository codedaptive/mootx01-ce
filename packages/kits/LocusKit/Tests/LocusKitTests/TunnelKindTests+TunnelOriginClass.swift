// TunnelKindTests+TunnelOriginClass.swift
// Tests for TunnelOriginClass: its raw values and Codable conformance.

import Foundation
import Testing
@testable import LocusKit

extension TunnelKindTests {

    // MARK: - TunnelOriginClass (spec § 5.6)

    @Test("TunnelOriginClass raw values match spec § 5.6")
    func tunnelOriginClassRawValues() {
        #expect(TunnelOriginClass.userExplicit.rawValue == 0)
        #expect(TunnelOriginClass.derived.rawValue == 1)
        #expect(TunnelOriginClass.imported.rawValue == 2)
        #expect(TunnelOriginClass.federatedSync.rawValue == 3)
        #expect(TunnelOriginClass.migration.rawValue == 4)
    }

    // MARK: - Codable conformance

    @Test("TunnelOriginClass is Codable")
    func tunnelOriginClassCodable() throws {
        let data = try JSONEncoder().encode(TunnelOriginClass.federatedSync)
        let decoded = try JSONDecoder().decode(TunnelOriginClass.self, from: data)
        #expect(decoded == .federatedSync)
    }
}
