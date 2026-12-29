// TunnelKindTests+TunnelLifecycle.swift
// Tests for TunnelLifecycle: its raw values and Codable conformance.

import Foundation
import Testing
@testable import LocusKit

extension TunnelKindTests {

    // MARK: - TunnelLifecycle (spec § 5.6)

    @Test("TunnelLifecycle raw values match spec § 5.6")
    func tunnelLifecycleRawValues() {
        #expect(TunnelLifecycle.active.rawValue == 0)
        #expect(TunnelLifecycle.proposed.rawValue == 1)
        #expect(TunnelLifecycle.superseded.rawValue == 2)
        #expect(TunnelLifecycle.withdrawn.rawValue == 3)
    }

    // MARK: - Codable conformance

    @Test("TunnelLifecycle is Codable")
    func tunnelLifecycleCodable() throws {
        let data = try JSONEncoder().encode(TunnelLifecycle.proposed)
        let decoded = try JSONDecoder().decode(TunnelLifecycle.self, from: data)
        #expect(decoded == .proposed)
    }
}
