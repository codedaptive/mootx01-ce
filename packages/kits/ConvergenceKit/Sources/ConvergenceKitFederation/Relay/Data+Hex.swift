// Data+Hex.swift — ConvergenceKitFederation
//
// Lowercase hex encoding of Data, used by the relays for URL path segments and log lines.

import Foundation

// MARK: - Data hex helpers

extension Data {
    /// Lowercase hex string (2 chars per byte). Used for URL path segments per spec §1.2.
    var hex: String {
        map { String(format: "%02x", $0) }.joined()
    }
}
