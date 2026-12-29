// CKErrorClass+ClassifyError.swift
//
// Classifies any Error: a CKError goes to the CKError table, anything else is
// a transient network failure.

import CloudKit
import Foundation

// MARK: - Classification

public extension CKErrorClass {

    /// Classify any `Error` into a transport-response posture.
    ///
    /// Non-CKError types (e.g. URLError) are treated as transient network failures
    /// and classified `.retryableBackoff(retryAfter: nil)`.
    static func classify(_ error: Error) -> CKErrorClass {
        guard let ckError = error as? CKError else {
            // Non-CKError: treat as transient network failure, apply backoff.
            return .retryableBackoff(retryAfter: nil)
        }
        return classify(ckError)
    }
}
