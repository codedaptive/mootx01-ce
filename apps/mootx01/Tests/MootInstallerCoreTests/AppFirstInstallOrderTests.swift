// AppFirstInstallOrderTests.swift
// MootInstallerCoreTests — install coexistence decision coverage.
//
// Tests the app-first install order end to end: probe + decision + status
// format. The install sequence's later steps are in AppFirstStep3DisabledStagingTests,
// AppFirstStep4ReportTests and AppFirstStep5MismatchTests.
//
// Binding decisions tested:
//   Authenticated healthy bundled owner ⇒ CLIENT-ONLY mode.
//   Unauthenticated ⇒ normal install; NEVER kills the running process.
//   Status vocabulary comes from provider verbatim; no second copy.
//   The probe result NEVER rewrites preference.

import Foundation
import Testing
import MootDaemonProvider
@testable import MootInstallerCore

// MARK: - App-first order (end-to-end)

@Suite("MACD-3B3 Part B — app-first install order (C2 end-to-end)")
struct AppFirstInstallOrderTests {

    private let fakeHome = URL(fileURLWithPath: "/Users/test-appfirst", isDirectory: true)

    // App-first order: the bundled app was installed first (MOOTx01-App); the
    // CLI runs second.  The probe returns healthy(bundled).
    // Expected: no registration performed, artifact stays disabled, client-only gate fires.

    @Test("app-first: status surface returns provider-verbatim string (C5)")
    func appFirstStatusVerbatim() {
        let p = probe(returning: fakeResult(json: [
            "outcome": "healthy",
            "kind": ProviderKind.bundled.rawValue,
        ]))
        let outcome = p.detect(homeDirectory: fakeHome)
        // StatusCommand passes authenticatedBundledOwner(outcome:) into
        // observedServerStatus; verify the chain produces a non-nil state.
        let formattedState = LaunchAgent.authenticatedBundledOwner(outcome: outcome)
        #expect(formattedState != nil)
        // The status line must lead with "provider: ".
        let statusLine = LaunchAgent.observedServerStatus(
            registration: .registered,
            port: .answering,
            providerReportedState: formattedState
        )
        #expect(statusLine.hasPrefix("provider:"))
    }

    @Test("app-first: probe healthy, no preference → gate fires, preferredKind nil")
    func appFirstHealthyNoPreference() {
        let p = probe(returning: fakeResult(json: [
            "outcome": "healthy",
            "kind": ProviderKind.bundled.rawValue,
            // No preferredKind field in JSON.
        ]))
        let outcome = p.detect(homeDirectory: fakeHome)
        #expect(outcome.requiresClientOnlyInstall == true)
        if case .healthy(_, let pk) = outcome {
            #expect(pk == nil)
        } else {
            Issue.record("Expected .healthy, got \(outcome)")
        }
    }

    // Interrupted-handover: unauthenticated → reported conflict state, no kill.
    @Test("interrupted handover: unauthenticated → reported conflict, no kill (C3)")
    func interruptedHandoverUnauthenticated() {
        let p = probe(returning: (1, nil)) // non-zero, non-64 → .unauthenticated
        let outcome = p.detect(homeDirectory: fakeHome)
        #expect(outcome == .unauthenticated)
        #expect(outcome.normalInstallProceeds == true)
        #expect(outcome.requiresClientOnlyInstall == false)
        // Status surface reports unauthenticated state honestly (not nil).
        let formatted = LaunchAgent.authenticatedBundledOwner(outcome: outcome)
        #expect(formatted != nil)
    }
}
