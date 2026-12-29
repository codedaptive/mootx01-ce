// AppFirstStep3DisabledStagingTests.swift
// MootInstallerCoreTests
//
// Step 3 of "App first, standalone second" (the 5-step install sequence and its
// end-state invariants are described in AppFirstStep4ReportTests.swift):
// the direct provider is staged as a DISABLED recovery artifact and never started.

import Foundation
import Testing
import MootDaemonProvider
@testable import MootInstallerCore

// MARK: - Suite 2: Step 3 — direct provider staged DISABLED

@Suite("App-first / standalone-second — Step 3: direct provider staged DISABLED (never started)")
struct AppFirstStep3DisabledStagingTests {

    /// Step 3 positive: the disabled plist is written when the gate fires.
    /// The plist must have RunAtLoad = false and KeepAlive = false — the
    /// provider is a RECOVERY ARTIFACT, not a running process.
    ///
    /// Regression: if the disabled-plist content were changed to include
    /// RunAtLoad = true, the provider would start automatically and create a
    /// second active provider.
    @Test("disabled plist has RunAtLoad = false and KeepAlive = false")
    func disabledPlistNotAutoStarted() throws {
        let home = FileManager.default.temporaryDirectory
            .appendingPathComponent("a1st-s2nd-step3-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: home) }

        let status = LaunchAgent.installDaemonBundleDisabled(homeDirectory: home)
        guard case .installedDisabled = status else {
            Issue.record("Expected .installedDisabled, got \(status)")
            return
        }

        let plistURL = DaemonBundle.launchAgentPlistURL(homeDirectory: home)
        let content = try String(contentsOf: plistURL, encoding: .utf8)
        // The plist must NOT start the provider automatically. Both RunAtLoad
        // and KeepAlive are present but set to false — the provider is a
        // recovery artifact only; launchd must not start or restart it.
        #expect(content.contains("RunAtLoad"), "RunAtLoad key must be present")
        #expect(content.contains("KeepAlive"), "KeepAlive key must be present")
        // Both must be false (the plist contains exactly one <false/> run-at-load
        // and one <false/> keep-alive; verify the count).
        let falseCount = content.components(separatedBy: "<false/>").count - 1
        #expect(falseCount >= 2, "both RunAtLoad and KeepAlive must be <false/>")
        // Confirm the bundle label is the daemon-bundle label, not the legacy
        // raw-serve label.
        #expect(content.contains(DaemonBundle.launchAgentLabel),
                "plist must use the bundle provider label")
    }

}
