// LegacyUnauthenticatedTests.swift
// MootInstallerCoreTests — install coexistence decision coverage.
//
// Tests the normal-install decision for unauthenticated and absent owners.
//
// Binding decisions tested:
//   Unauthenticated ⇒ normal install; NEVER kills the running process.
//   Absent ⇒ normal install.

import Foundation
import Testing
import MootDaemonProvider
@testable import MootInstallerCore

// MARK: - Legacy and unauthenticated → normal install, no kill

@Suite("MACD-3B3 C3 — legacy and unauthenticated handling")
struct LegacyUnauthenticatedTests {

    @Test("unauthenticated → normalInstallProceeds, no kill")
    func unauthenticatedNormalInstall() {
        let outcome = OwnershipProbeOutcome.unauthenticated
        // Normal install proceeds — the unauthenticated process is left running.
        #expect(outcome.normalInstallProceeds == true)
        #expect(outcome.requiresClientOnlyInstall == false)
        #expect(outcome.blocksInstallByVersionMismatch == false)
    }

    @Test("absent → normalInstallProceeds")
    func absentNormalInstall() {
        let outcome = OwnershipProbeOutcome.absent
        #expect(outcome.normalInstallProceeds == true)
        #expect(outcome.requiresClientOnlyInstall == false)
        #expect(outcome.blocksInstallByVersionMismatch == false)
    }
}
