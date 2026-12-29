// AppFirstStep4ReportTests.swift
// MootInstallerCoreTests
//
// Design: "App first, standalone second" — 5-step install sequence.
//
// The install-coexistence suites (ClientOnlyGateTests through
// AppFirstInstallOrderTests) verify the gate-logic and status-format decisions
// in isolation. AppFirstStep3DisabledStagingTests, this file and
// AppFirstStep5MismatchTests check disabled staging, provider status and
// mismatch refusals within the install sequence:
//
//   Step 1: mootx01 install authenticates the bundled provider
//             (probe returns healthy(bundled)).
//   Step 2: Install CLI and write MCP client config.
//   Step 3: Stage the direct provider as a DISABLED recovery artifact.
//             Never registers or starts it — RunAtLoad must be false.
//   Step 4: Record and report "Using MOOTx01-App resident provider".
//   Step 5: A CLI/client mismatch reports the required update and NEVER
//             starts a second provider.
//
// End-state invariants (design mandate, §Decision):
//   ES-1: One logical service — the bundled provider is the sole active owner.
//   ES-2: One active provider — standaloneRegistered is NOT reached.
//   ES-3: One writable estate — no second SQLite open authority is created.
//
// Each test documents what regression would make it fail.
//
// BLOCKED paths (require live entitled provider + App Store-signed bundle):
//   - Real subprocess authentication of the bundled provider executable
//   - Real SMAppService registration status for the bundled helper
//   - Real SQLite open on the bundled provider's canonical estate

import Foundation
import Testing
import MootDaemonProvider
@testable import MootInstallerCore

// MARK: - Probe injection helper

private func bundledHealthyProbe(
    kind: ProviderKind = .bundled,
    preferredKind: ProviderKind? = .bundled
) -> ProviderOwnershipProbe {
    let json = NSMutableDictionary()
    json["outcome"] = "healthy"
    json["kind"] = kind.rawValue
    if let pk = preferredKind { json["preferredKind"] = pk.rawValue }
    let data = try! JSONSerialization.data(withJSONObject: json, options: [.sortedKeys])
    let string = String(data: data, encoding: .utf8)!
    return ProviderOwnershipProbe(runner: { _, _ in (0, string) })
}

// MARK: - Suite 3: Step 4 — "Using MOOTx01-App resident provider" report

@Suite("App-first / standalone-second — Step 4: resident provider reported, not second-guessed")
struct AppFirstStep4ReportTests {

    private let fakeHome = URL(fileURLWithPath: "/Users/test-a1st-s2nd", isDirectory: true)

    /// Step 4: the status surface reports the bundled owner's own state
    /// verbatim — it does NOT report "registered" or "answering" vocabulary
    /// from the CLI's own observation (C5 mandate, no second copy).
    ///
    /// Regression: if the status format were derived from CLI-side registration
    /// or port observations instead of the provider's own authenticated report,
    /// the design's "parallel copies fail" rule would be violated.
    @Test("observedServerStatus with bundled-owner outcome leads with 'provider:' prefix")
    func statusLeadsWithProviderPrefix() {
        let probe = bundledHealthyProbe()
        let outcome = probe.detect(homeDirectory: fakeHome)

        let ownerString = LaunchAgent.authenticatedBundledOwner(outcome: outcome)
        #expect(ownerString != nil,
                "healthy bundled owner must produce a non-nil status string")

        let statusLine = LaunchAgent.observedServerStatus(
            registration: .registered,
            port: .answering,
            providerReportedState: ownerString
        )
        // ES-1: the status line leads with "provider:" — the CLI's own
        // "registered/answering" vocabulary is suppressed when the provider
        // speaks for itself.
        #expect(statusLine.hasPrefix("provider:"),
                "status must start with 'provider:' not 'registered'")
        #expect(!statusLine.contains("registered"),
                "registered vocabulary must be suppressed when provider reports")
        #expect(!statusLine.contains("answering"),
                "port-answering vocabulary must be suppressed when provider reports")
    }

    /// Step 4: the bundled owner's kind appears in the report without
    /// paraphrase — the caller cannot add its own interpretation.
    ///
    /// Regression: if the kind were translated to a different string (e.g.,
    /// "app provider" instead of "bundled-helper"), the status vocabulary
    /// would diverge from the provider's own wire format.
    @Test("bundled-owner status string contains the kind rawValue verbatim")
    func statusContainsBundledKindVerbatim() {
        let probe = bundledHealthyProbe(kind: .bundled, preferredKind: .bundled)
        let outcome = probe.detect(homeDirectory: fakeHome)
        let ownerString = LaunchAgent.authenticatedBundledOwner(outcome: outcome)!

        #expect(ownerString.contains(ProviderKind.bundled.rawValue),
                "bundled-helper rawValue must appear verbatim in status")
    }
}
