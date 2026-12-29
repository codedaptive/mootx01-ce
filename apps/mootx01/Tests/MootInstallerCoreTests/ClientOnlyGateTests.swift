// ClientOnlyGateTests.swift
// MootInstallerCoreTests — install coexistence decision coverage.
//
// Tests the client-only gate promoted to OwnershipProbeOutcome itself.
//
// Binding decision tested:
//   Authenticated healthy bundled owner ⇒ CLIENT-ONLY mode.

import Foundation
import Testing
import MootDaemonProvider
@testable import MootInstallerCore

// MARK: - Client-only install gate

@Suite("MACD-3B3 C2 — client-only install gate")
struct ClientOnlyGateTests {

    @Test("healthy bundled owner → requiresClientOnlyInstall true")
    func healthyBundledOwnerRequiresClientOnly() {
        let outcome = OwnershipProbeOutcome.healthy(kind: .bundled, preferredKind: .bundled)
        #expect(outcome.requiresClientOnlyInstall == true)
        #expect(outcome.normalInstallProceeds == false)
        #expect(outcome.blocksInstallByVersionMismatch == false)
    }

    @Test("healthy bundled owner with no preference → requiresClientOnlyInstall true")
    func healthyBundledOwnerNoPreferenceRequiresClientOnly() {
        let outcome = OwnershipProbeOutcome.healthy(kind: .bundled, preferredKind: nil)
        #expect(outcome.requiresClientOnlyInstall == true)
    }

    @Test("healthy direct owner does NOT trigger client-only (direct owner is standalone)")
    func healthyDirectOwnerNotClientOnly() {
        // A direct-install (standalone) owner is a different registration
        // channel.  The client-only gate is ONLY for bundled owners.
        let outcome = OwnershipProbeOutcome.healthy(kind: .direct, preferredKind: .direct)
        #expect(outcome.requiresClientOnlyInstall == false)
    }
}
