// validateKitID.swift
//
// The kit-ID check every schema registration runs.

import Foundation

/// Keeps kit ownership equality identical across ports without changing Swift String semantics.
/// Requires a non-empty ID of UTF-8 bytes 0x21 through 0x7E, with punctuation allowed.
package func validateKitID(_ kitID: String) throws {
    guard !kitID.utf8.isEmpty, kitID.utf8.allSatisfy({ (0x21...0x7E).contains($0) }) else {
        throw StorageError.constraintViolation(detail: "kit ID must be non-empty printable ASCII (0x21-0x7E)")
    }
}
