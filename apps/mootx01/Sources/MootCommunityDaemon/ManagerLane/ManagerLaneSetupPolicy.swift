// ManagerLaneSetupPolicy.swift
//
// The manager lane's setup-window policy.

import Foundation

/// The setup window that lets moot-mgr set or reset the manager lane password.
///
/// The window's code is held in memory only: it is never logged and never written to
/// disk, and neither is the password it admits.
public enum ManagerLaneSetupPolicy {
    /// The window closes 300 seconds after it opens, and a successful set closes it at
    /// once: each window admits one password set.
    public static let windowSeconds: TimeInterval = 300
    /// The code is 10 characters from `codeAlphabet`, 5 bits each: 50 bits.
    public static let codeLength = 10
    /// Crockford base32 (no I, L, O or U), 32 characters, so one random byte maps to a
    /// character as `byte % 32` with no bias (32 divides 256).
    public static let codeAlphabet = "0123456789ABCDEFGHJKMNPQRSTVWXYZ"
    /// The 5th wrong code presented to a window closes it.
    public static let maxWrongCodes = 5
}
