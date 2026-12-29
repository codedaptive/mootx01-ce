// UpgradeError.swift
//
// The errors the online upgrade path throws.

import Foundation

/// Errors thrown by the online upgrade path.
public enum UpgradeError: Error, Sendable {
    /// GitHub API returned an unexpected payload (missing or malformed tag_name).
    case invalidAPIResponse(String)
    /// SHA-256 of the downloaded asset does not match checksums.txt.
    case checksumMismatch(String)
    /// Detached minisign verification of checksums.txt failed or could not run.
    case signatureVerificationFailed(String)
    /// tar extraction exited non-zero or the expected binary was absent.
    case extractionFailed(String)
    /// Binary write failed due to insufficient permissions.
    case permissionDenied(String)
}
