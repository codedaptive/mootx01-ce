// IncompatibleBlocksInstallTests.swift
// MootInstallerCoreTests — install coexistence decision coverage.
//
// Tests every version-mismatch verdict row.
//
// Binding decision tested:
//   Incompatible owner ⇒ block install, verdict verbatim.

import Foundation
import Testing
import MootDaemonProvider
@testable import MootInstallerCore

// MARK: - Incompatible owner blocks install

@Suite("MACD-3B3 C4 — incompatible owner blocks install")
struct IncompatibleBlocksInstallTests {

    @Test("incompatible (.updateApp) → install blocked, verdict available verbatim")
    func incompatibleUpdateApp() {
        let outcome = OwnershipProbeOutcome.incompatible(verdict: .updateApp)
        #expect(outcome.blocksInstallByVersionMismatch == true)
        #expect(outcome.requiresClientOnlyInstall == false)
        #expect(outcome.normalInstallProceeds == false)
        // Verify the verdict is recoverable for user-facing messaging.
        if case .incompatible(let verdict) = outcome {
            #expect(verdict == .updateApp)
        } else {
            Issue.record("Expected .incompatible, got \(outcome)")
        }
    }

    @Test("incompatible (.updateCliService) → install blocked")
    func incompatibleUpdateCliService() {
        let outcome = OwnershipProbeOutcome.incompatible(verdict: .updateCliService)
        #expect(outcome.blocksInstallByVersionMismatch == true)
        #expect(outcome.normalInstallProceeds == false)
    }

    @Test("incompatible (.updateCliClient) → install blocked")
    func incompatibleUpdateCliClient() {
        let outcome = OwnershipProbeOutcome.incompatible(verdict: .updateCliClient)
        #expect(outcome.blocksInstallByVersionMismatch == true)
    }

    @Test("incompatible (.generationDowngrade) → install blocked")
    func incompatibleGenerationDowngrade() {
        let outcome = OwnershipProbeOutcome.incompatible(verdict: .generationDowngrade)
        #expect(outcome.blocksInstallByVersionMismatch == true)
    }

    @Test("incompatible (.keepOwnerNoOverlap) → install blocked")
    func incompatibleKeepOwnerNoOverlap() {
        let outcome = OwnershipProbeOutcome.incompatible(verdict: .keepOwnerNoOverlap)
        #expect(outcome.blocksInstallByVersionMismatch == true)
    }
}
