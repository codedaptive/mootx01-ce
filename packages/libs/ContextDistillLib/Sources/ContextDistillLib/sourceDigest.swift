// SHA-256 content fingerprint; mirrors source_digest in distill_plus_converter.py.
// CryptoKit provides SHA-256; Foundation provides String(format:) for the hex encoding.

import CryptoKit
import Foundation

// MARK: - Source digest

/// Returns the SHA-256 hex digest of `content` encoded as UTF-8.
///
/// Mirrors Python's `source_digest`.
///
/// Used to fingerprint estate records and verify identity between the Swift
/// port and the Python oracle.
public func sourceDigest(_ content: String) -> String {
    let bytes = Array(content.utf8)
    let digest = SHA256.hash(data: bytes)
    // Hex-encode with zero-padded lowercase two-char bytes, as hashlib does.
    return digest.map { String(format: "%02x", $0) }.joined()
}
