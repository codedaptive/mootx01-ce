// LocalAuthenticationAuthority.swift
//
// The production `UnlockAuthority` backend: calls
// `LAContext.evaluatePolicy(.deviceOwnerAuthentication)` to obtain
// Touch ID / Apple Watch / account-password attestation from the OS.
//
// Policy choice: `.deviceOwnerAuthentication` (not
// `.deviceOwnerAuthenticationWithBiometrics`) degrades gracefully to the
// macOS account password when biometrics are unavailable or the device
// lacks a sensor, keeping the CLI usable from any Terminal session.
//
// We NEVER prompt the user for a mootx01-specific password on macOS —
// the OS attests user presence through the system credential store
// through LocalAuthentication; mootx01 stores no password on macOS.

#if os(macOS)
import Foundation
import LocalAuthentication
import AriaMCP   // SensitivityTier

// MARK: - Production backend

/// `LocalAuthentication`-backed implementation — the primary macOS backend.
///
/// Evaluates `.deviceOwnerAuthentication`, which allows Touch ID, Apple Watch,
/// or the macOS account password as a fallback, per system security policy.
///
/// The `LAContext` is created fresh on each call so there is no credential
/// reuse across unlock operations — each call requires the user to present
/// their credential again. This matches the expectation that each
/// `mootx01 unlock` invocation is an independent authentication event.
struct LocalAuthenticationAuthority: UnlockAuthority {

    func requestApproval(tier: SensitivityTier, reason: String) async throws -> Bool {
        let context = LAContext()
        var authError: NSError?

        guard context.canEvaluatePolicy(.deviceOwnerAuthentication, error: &authError) else {
            throw UnlockAuthorityError.unavailable(
                authError?.localizedDescription ?? "LocalAuthentication unavailable on this device"
            )
        }

        do {
            return try await context.evaluatePolicy(
                .deviceOwnerAuthentication,
                localizedReason: reason
            )
        } catch let laError as LAError {
            switch laError.code {
            case .userCancel, .appCancel, .systemCancel:
                // User dismissed the prompt or the system cancelled it —
                // return false so the caller can print a friendly message
                // rather than an error.
                return false
            case .userFallback:
                // User tapped the fallback button and then cancelled the
                // fallback password dialog.
                return false
            default:
                throw UnlockAuthorityError.evaluationFailed(laError.localizedDescription)
            }
        }
    }
}

#endif
