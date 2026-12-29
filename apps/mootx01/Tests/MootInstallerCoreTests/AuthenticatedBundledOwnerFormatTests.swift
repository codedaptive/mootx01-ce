// AuthenticatedBundledOwnerFormatTests.swift
// MootInstallerCoreTests — install coexistence decision coverage.
//
// Tests LaunchAgent.authenticatedBundledOwner formatting and its hand-off to
// observedServerStatus.
//
// Binding decision tested:
//   Status vocabulary comes from provider verbatim; no second copy.

import Foundation
import Testing
import MootDaemonProvider
@testable import MootInstallerCore
import ServingLib

// MARK: - LaunchAgent.authenticatedBundledOwner formatting

@Suite("MACD-3B3 C5 — LaunchAgent.authenticatedBundledOwner status formatting")
struct AuthenticatedBundledOwnerFormatTests {

    @Test("absent → nil (falls through to registration/port observation)")
    func absentReturnsNil() {
        // .absent means no authenticated owner; observedServerStatus should use
        // the registration/port observation, not a provider-reported string.
        let result = LaunchAgent.authenticatedBundledOwner(outcome: .absent)
        #expect(result == nil)
    }

    @Test("healthy bundled with preferred → includes kind and preferred fields")
    func healthyBundledWithPreferred() {
        let result = LaunchAgent.authenticatedBundledOwner(
            outcome: .healthy(kind: .bundled, preferredKind: .bundled)
        )
        // Must include both kind and preferred fields from the provider's vocab.
        #expect(result != nil)
        #expect(result!.contains("healthy"))
        #expect(result!.contains(ProviderKind.bundled.rawValue))
        #expect(result!.contains("preferred"))
    }

    @Test("healthy bundled without preferred → includes kind; no preferred field")
    func healthyBundledNoPreferred() {
        let result = LaunchAgent.authenticatedBundledOwner(
            outcome: .healthy(kind: .bundled, preferredKind: nil)
        )
        #expect(result != nil)
        #expect(result!.contains("healthy"))
        #expect(result!.contains(ProviderKind.bundled.rawValue))
        #expect(!result!.contains("preferred"))
    }

    @Test("healthy direct → surfaces kind: direct-install")
    func healthyDirect() {
        let result = LaunchAgent.authenticatedBundledOwner(
            outcome: .healthy(kind: .direct, preferredKind: nil)
        )
        #expect(result != nil)
        #expect(result!.contains(ProviderKind.direct.rawValue))
    }

    @Test("incompatible → surfaces verdict rawValue verbatim (C4 mandate)")
    func incompatibleSurfacesVerdictVerbatim() {
        for verdict in VersionCompatibilityVerdict.allCases {
            let result = LaunchAgent.authenticatedBundledOwner(
                outcome: .incompatible(verdict: verdict)
            )
            // Each verdict rawValue must appear verbatim — no paraphrase.
            #expect(result != nil, "Expected non-nil for verdict \(verdict)")
            #expect(result!.contains(verdict.rawValue),
                    "Expected verbatim rawValue '\(verdict.rawValue)' in '\(result!)'")
        }
    }

    @Test("unauthenticated → non-nil string indicating authentication failure")
    func unauthenticatedNonNil() {
        let result = LaunchAgent.authenticatedBundledOwner(outcome: .unauthenticated)
        #expect(result != nil)
        #expect(result!.contains("authentication failed") || result!.contains("unauthenticated"))
    }

    @Test("observedServerStatus receives authenticatedBundledOwner result verbatim")
    func observedServerStatusPassthrough() {
        // Verify the two-call chain: authenticatedBundledOwner → observedServerStatus.
        // observedServerStatus prefixes the string with "provider: "; the rest is
        // verbatim (no second interpretation).
        let formattedState = LaunchAgent.authenticatedBundledOwner(
            outcome: .healthy(kind: .bundled, preferredKind: .bundled)
        )!
        let statusLine = LaunchAgent.observedServerStatus(
            registration: .registered,
            port: .answering,
            providerReportedState: formattedState
        )
        // The full status line must be exactly "provider: <formattedState>" —
        // not the registration/port vocabulary.
        #expect(statusLine == "provider: \(formattedState)")
        #expect(!statusLine.contains("registered"))
        #expect(!statusLine.contains("answering"))
    }
}
