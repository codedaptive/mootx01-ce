// lanFingerprintFromPublicKey.swift — ConvergenceKitFederation
//
// The short public-key fingerprint carried in the discovery TXT record.

import Foundation
import Crypto

// MARK: - Fingerprint

/// Compute the short public-key fingerprint from a raw Ed25519 public-key blob.
///
/// The fingerprint is the first 8 bytes of SHA-256(publicKey), hex-encoded as
/// 16 lowercase characters. This is the ONLY identity token carried in the TXT
/// record: it uniquely identifies the estate without exposing the raw key bytes
/// to passive observers on the network.
///
/// - Parameter publicKey: 32-byte Ed25519 verifying key (from LocalIdentity.publicKey).
/// - Returns: 16-character lowercase hex string.
public func lanFingerprintFromPublicKey(_ publicKey: Data) -> String {
    // SHA-256 is available via swift-crypto (already a ConvergenceKitFederation dep).
    // We take only the first 8 bytes — sufficient for a short, human-distinguishable
    // fingerprint in the local-network discovery context. This is NOT a
    // security-critical comparison (that role is played by the full Ed25519 key in
    // the pairing handshake). It is a display/correlation token.
    let digest = SHA256.hash(data: publicKey)
    return digest.prefix(8).map { String(format: "%02x", $0) }.joined()
}
