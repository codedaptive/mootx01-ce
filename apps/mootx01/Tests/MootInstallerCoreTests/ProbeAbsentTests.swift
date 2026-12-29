// ProbeAbsentTests.swift
//
// MootInstallerCoreTests: ProviderOwnershipProbe.detect's absent outcomes.

import Foundation
import Testing
import MootDaemonProvider
@testable import MootInstallerCore

// MARK: - Absent cases

@Suite("ProviderOwnershipProbe — absent")
struct ProbeAbsentTests {

    @Test("binary absent (code -1) → .absent")
    func binaryAbsent() {
        let p = probe(returning: (-1, nil))
        #expect(p.detect(homeDirectory: fakeHome) == .absent)
    }

    @Test("shell mode unrecognised (code 64) → .absent, not .unauthenticated")
    func shellModeAbsent() {
        // Code 64 is the DaemonShellMain.usageText default case — the installed
        // bundle predates the owner-status mode.  This must map to .absent, not
        // .unauthenticated, because the absence of the mode is a missing
        // capability, not an authentication failure.
        let p = probe(returning: (64, "usage: mootx01-daemon self-report"))
        let outcome = p.detect(homeDirectory: fakeHome)
        #expect(outcome == .absent)
        // Explicitly assert it is NOT unauthenticated — the key TDD claim.
        if case .unauthenticated = outcome {
            Issue.record("mode-absent should map to .absent, got .unauthenticated")
        }
    }

    @Test("descriptor file absent (subprocess outcome=absent) → .absent")
    func descriptorAbsent() {
        let p = probe(returning: fakeResult(json: [
            "mode": "owner-status",
            "outcome": "absent",
        ]))
        #expect(p.detect(homeDirectory: fakeHome) == .absent)
    }

}
