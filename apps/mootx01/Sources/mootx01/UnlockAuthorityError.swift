// UnlockAuthorityError.swift
//
// UnlockAuthorityError: the errors an `UnlockAuthority` implementation raises.

#if os(macOS)
import Foundation
import LocalAuthentication
import AriaMCP   // SensitivityTier

// MARK: - Error type

/// Errors raised by `UnlockAuthority` implementations.
enum UnlockAuthorityError: Error, LocalizedError {
    /// LocalAuthentication could not be evaluated on this device or OS version.
    case unavailable(String)
    /// The evaluation completed but returned an error other than a user-cancel.
    case evaluationFailed(String)

    var errorDescription: String? {
        switch self {
        case .unavailable(let reason):
            return "Authentication unavailable: \(reason)"
        case .evaluationFailed(let reason):
            return "Authentication failed: \(reason)"
        }
    }
}

#endif
