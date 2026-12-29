// ProbeFailClosedTests.swift
//
// MootInstallerCoreTests: ProviderOwnershipProbe.detect's fail-closed paths.

import Foundation
import Testing
import MootDaemonProvider
@testable import MootInstallerCore

// MARK: - Fail-closed cases

@Suite("ProviderOwnershipProbe — fail-closed")
struct ProbeFailClosedTests {

    @Test("non-zero non-64 exit code → .unauthenticated (fail-closed)")
    func nonZeroExitCode() {
        // Any other non-zero exit (e.g., 1, 2) should fail-closed.
        let p = probe(returning: (1, nil))
        #expect(p.detect(homeDirectory: fakeHome) == .unauthenticated)
    }

    @Test("malformed JSON output → .unauthenticated (fail-closed)")
    func malformedJSON() {
        let p = probe(returning: (0, "not valid json at all"))
        #expect(p.detect(homeDirectory: fakeHome) == .unauthenticated)
    }

    @Test("nil output with code 0 → .unauthenticated (fail-closed)")
    func nilOutputCode0() {
        let p = probe(returning: (0, nil))
        #expect(p.detect(homeDirectory: fakeHome) == .unauthenticated)
    }

    @Test("JSON missing outcome field → .unauthenticated (fail-closed)")
    func missingOutcomeField() {
        let p = probe(returning: fakeResult(json: ["mode": "owner-status"]))
        #expect(p.detect(homeDirectory: fakeHome) == .unauthenticated)
    }

    @Test("unknown outcome string → .unauthenticated (fail-closed)")
    func unknownOutcomeString() {
        let p = probe(returning: fakeResult(json: [
            "mode": "owner-status",
            "outcome": "some-future-outcome-string",
        ]))
        #expect(p.detect(homeDirectory: fakeHome) == .unauthenticated)
    }
}
