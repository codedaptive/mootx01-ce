// LaunchAgent+ObservedServerStatus.swift
//
// The one observed status line for the daemon provider.

import Foundation
import MootDaemonProvider

extension LaunchAgent {
    /// The one observed status line for the daemon provider.
    ///
    /// Registration, PID, or an answering port is NEVER reported as a
    /// running/ready server. Readiness comes exclusively from the provider's
    /// OWN authenticated report (`providerReportedState`, the arbiter wire
    /// encoding the signed provider printed) — passed through VERBATIM so
    /// this surface owns no second copy of the arbiter vocabulary
    /// ("parallel copies fail").
    public static func observedServerStatus(
        registration: DaemonRegistrationObservation,
        port: DaemonPortObservation,
        providerReportedState: String?
    ) -> String {
        if let state = providerReportedState {
            return "provider: \(state)"
        }
        switch (registration, port) {
        case (.registered, .answering):
            return "registered; port answering (unverified — not proof of readiness)"
        case (.registered, .unbound):
            return "registered (not started)"
        case (.none, .answering):
            return "unverified port holder (not proof of readiness)"
        case (.none, .unbound):
            return "not installed"
        }
    }

    /// Convert an `OwnershipProbeOutcome` into the `providerReportedState`
    /// string for `observedServerStatus`.
    ///
    /// This is the SINGLE authoritative format point for the probe result →
    /// status-vocabulary mapping.  `StatusCommand` must not hold a second
    /// copy of this mapping ("parallel copies fail").
    ///
    /// `.absent` returns `nil` so `observedServerStatus` falls back to the
    /// registration/port observation — there is no provider state to report
    /// when no authenticated owner was found.
    ///
    /// The outcome strings are the provider's own wire vocabulary (decoded
    /// from the `owner-status` JSON); this function formats them into the
    /// one-line summary `observedServerStatus` prepends with `"provider: "`.
    public static func authenticatedBundledOwner(
        outcome: OwnershipProbeOutcome
    ) -> String? {
        switch outcome {
        case .absent:
            // No authenticated owner: fall through to registration/port observation.
            return nil
        case .healthy(let kind, let preferredKind):
            if let preferred = preferredKind {
                return "healthy (kind: \(kind.rawValue), preferred: \(preferred.rawValue))"
            }
            return "healthy (kind: \(kind.rawValue))"
        case .incompatible(let verdict):
            // Surface the verbatim verdict — do not rephrase.
            return "version mismatch: \(verdict.rawValue)"
        case .unauthenticated:
            return "present; authentication failed"
        }
    }
}
