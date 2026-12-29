// ProbeCoexistenceIntegrationTests.swift
// MootInstallerCoreTests — install coexistence decision coverage.
//
// Tests the probe decode + coexistence decision chain end to end, through an
// injected probe runner (no subprocess).

import Foundation
import Testing
import MootDaemonProvider
@testable import MootInstallerCore

// MARK: - Full probe decode + coexistence integration

@Suite("MACD-3B3 probe+coexistence integration")
struct ProbeCoexistenceIntegrationTests {

    private let fakeHome = URL(fileURLWithPath: "/Users/test-coex", isDirectory: true)

    @Test("healthy bundled → detect returns .healthy, clientOnly gate fires")
    func healthyBundledEndToEnd() {
        let p = probe(returning: fakeResult(json: [
            "mode": "owner-status",
            "outcome": "healthy",
            "kind": ProviderKind.bundled.rawValue,
            "preferredKind": ProviderKind.bundled.rawValue,
        ]))
        let outcome = p.detect(homeDirectory: fakeHome)
        #expect(outcome.requiresClientOnlyInstall == true)
        #expect(outcome.blocksInstallByVersionMismatch == false)
        #expect(outcome.normalInstallProceeds == false)
    }

    @Test("absent → detect returns .absent, normal install gate fires")
    func absentEndToEnd() {
        let p = probe(returning: (-1, nil))
        let outcome = p.detect(homeDirectory: fakeHome)
        #expect(outcome.requiresClientOnlyInstall == false)
        #expect(outcome.blocksInstallByVersionMismatch == false)
        #expect(outcome.normalInstallProceeds == true)
    }

    @Test("mode-absent (code 64) → .absent, normal install, not unauthenticated")
    func modeAbsentEndToEnd() {
        let p = probe(returning: (64, "usage text"))
        let outcome = p.detect(homeDirectory: fakeHome)
        #expect(outcome == .absent)
        #expect(outcome.requiresClientOnlyInstall == false)
        #expect(outcome.normalInstallProceeds == true)
    }
}
