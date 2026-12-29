// ProbeUnauthenticatedTests.swift
//
// MootInstallerCoreTests: ProviderOwnershipProbe.detect's unauthenticated outcomes.

import Foundation
import Testing
import MootDaemonProvider
@testable import MootInstallerCore
import ServingLib

// MARK: - Unauthenticated cases

@Suite("ProviderOwnershipProbe — unauthenticated")
struct ProbeUnauthenticatedTests {

    @Test("crafted descriptor with wrong MAC → .unauthenticated")
    func wrongMacImpostor() {
        // An impostor process writes a descriptor with a squatted port but cannot
        // produce a valid MAC without K_install.  The bundle subprocess detects this
        // and reports unauthenticated.
        let p = probe(returning: fakeResult(json: [
            "mode": "owner-status",
            "outcome": "unauthenticated",
        ]))
        #expect(p.detect(homeDirectory: fakeHome) == .unauthenticated)
    }

    @Test("legacy schema-2 descriptor → .unauthenticated (no kill, no replace)")
    func legacySchema2Descriptor() {
        // A schema-2 descriptor is classified unauthenticated by the probe.
        // The probe must NOT kill or replace the process running
        // behind it.  Callers use this classification to skip client-only install
        // (the legacy provider runs on; the CLI does not register a second daemon).
        let p = probe(returning: fakeResult(json: [
            "mode": "owner-status",
            "outcome": "unauthenticated",
            "verdict": VersionCompatibilityVerdict.legacyNotEligibleForAutomatedTakeover.rawValue,
        ]))
        #expect(p.detect(homeDirectory: fakeHome) == .unauthenticated)
    }

}
