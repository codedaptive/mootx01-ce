// AppFirstStep5MismatchTests.swift
// MootInstallerCoreTests
//
// Step 5 of "App first, standalone second" (the 5-step install sequence and its
// end-state invariants are described in AppFirstStep4ReportTests.swift):
// a version mismatch blocks install and never starts a second provider.

import Foundation
import Testing
import MootDaemonProvider
@testable import MootInstallerCore
import ServingLib

// MARK: - Probe injection helper

private func incompatibleProbe(verdict: VersionCompatibilityVerdict) -> ProviderOwnershipProbe {
    let json: [String: String] = [
        "outcome": "incompatible",
        "verdict": verdict.rawValue,
    ]
    let data = try! JSONSerialization.data(withJSONObject: json, options: [.sortedKeys])
    let string = String(data: data, encoding: .utf8)!
    return ProviderOwnershipProbe(runner: { _, _ in (0, string) })
}

// MARK: - Suite 4: Step 5 — mismatch blocks install; never starts a second provider

@Suite("App-first / standalone-second — Step 5: mismatch blocks install, never second provider (ES-1/ES-2)")
struct AppFirstStep5MismatchTests {

    private let fakeHome = URL(fileURLWithPath: "/Users/test-a1st-s2nd", isDirectory: true)

    /// Step 5: an incompatible verdict (any direction) blocks install
    /// entirely. The CLI must NOT start a second provider as a workaround.
    ///
    /// Regression: if `blocksInstallByVersionMismatch` returned false for any
    /// verdict, the install path could proceed and start a second provider —
    /// directly violating ES-2 (exactly one active provider).
    @Test("all incompatible verdicts block install (ES-2: never two active providers)")
    func allVerdictsBlockInstall() {
        for verdict in VersionCompatibilityVerdict.allCases {
            let probe = incompatibleProbe(verdict: verdict)
            let outcome = probe.detect(homeDirectory: fakeHome)
            #expect(outcome.blocksInstallByVersionMismatch == true,
                    "verdict \(verdict.rawValue) must block install")
            #expect(outcome.requiresClientOnlyInstall == false,
                    "incompatible must not fire client-only gate")
            #expect(outcome.normalInstallProceeds == false,
                    "incompatible must not proceed with any install")
        }
    }

    /// Step 5: an incompatible outcome carries the verdict verbatim — the
    /// update direction message must not be paraphrased.
    ///
    /// Regression: if the verdict were paraphrased or lost, the user would
    /// receive an incorrect or unhelpful update direction.
    @Test("incompatible status surfaces verdict rawValue verbatim (no paraphrase)")
    func incompatibleStatusVerdictVerbatim() {
        for verdict in VersionCompatibilityVerdict.allCases {
            let probe = incompatibleProbe(verdict: verdict)
            let outcome = probe.detect(homeDirectory: fakeHome)
            let ownerString = LaunchAgent.authenticatedBundledOwner(outcome: outcome)
            #expect(ownerString != nil,
                    "incompatible must produce a non-nil status string for \(verdict)")
            #expect(ownerString!.contains(verdict.rawValue),
                    "verdict '\(verdict.rawValue)' must appear verbatim in status string")
        }
    }
}
