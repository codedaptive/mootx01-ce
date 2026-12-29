// UnlockAuthority.swift — sensitivity unlock: identity-verification
// seam for the `mootx01 unlock` CLI command (macOS only).
//
// The PROTOCOL (`UnlockAuthority`) hides the per-platform mechanism so
// `UnlockCommand` can be tested without a real biometric prompt. Any
// conforming type receives a SensitivityTier and a localised reason
// string and returns `true` if the user was verified. The production
// backend is `LocalAuthenticationAuthority` (LocalAuthenticationAuthority.swift);
// its errors are `UnlockAuthorityError` (UnlockAuthorityError.swift).
//
// Nothing in this file compiles off macOS; the `#if` below gates it.

#if os(macOS)
import Foundation
import LocalAuthentication
import AriaMCP   // SensitivityTier

// MARK: - Protocol

/// The identity-verification seam for sensitivity unlock.
///
/// `UnlockCommand` calls `requestApproval(tier:reason:)` before sending a
/// grant request to the daemon's `/api/control/unlock` REST endpoint.
///
/// Separating authentication from the HTTP call lets unit tests substitute an
/// always-allow or always-deny stub without requiring a real biometric sensor
/// or a live daemon.
protocol UnlockAuthority: Sendable {
    /// Request the user's approval to unlock `tier`.
    ///
    /// - Parameters:
    ///   - tier: The sensitivity tier being unlocked.
    ///   - reason: A user-visible string describing why access is needed.
    ///             Shown by LocalAuthentication in the system prompt dialog.
    /// - Returns: `true` if the user was verified; `false` if they cancelled
    ///            or the policy was not available.
    /// - Throws: `UnlockAuthorityError` if LocalAuthentication is unavailable
    ///           or returns an error beyond a user-cancel.
    func requestApproval(tier: SensitivityTier, reason: String) async throws -> Bool
}

#endif // os(macOS)
