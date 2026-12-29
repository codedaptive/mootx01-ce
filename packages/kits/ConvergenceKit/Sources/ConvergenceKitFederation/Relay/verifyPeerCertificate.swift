// verifyPeerCertificate.swift — ConvergenceKitFederation
//
// The pure peer-certificate check behind LANRelay's custom TLS verify block.

import Foundation
import MootProductIdentity
@preconcurrency import Security
import os

private let logger = Logger(
    subsystem: MootProductIdentity.Logging.subsystem,
    category: "LANRelayTLS"
)

// MARK: - Peer certificate verifier (pure functions, testable without Network.framework)

/// Verify that a peer TLS certificate's Ed25519 fingerprint appears in `knownPeers`.
///
/// This is the core of the custom `sec_protocol_options_set_verify_block`. It is a
/// pure function (no I/O, no Network.framework) and can be unit-tested directly.
///
/// Returns `true` (accept) when the fingerprint is in `knownPeers`.
/// Returns `false` (reject) for: cert unavailable, extension missing, fingerprint
/// malformed, or fingerprint not in `knownPeers`.
func verifyPeerCertificate(_ trust: SecTrust, against knownPeers: Set<Data>) -> Bool {
    // Extract leaf certificate from trust chain.
    // SecTrustCopyCertificateChain is the macOS 12+ replacement for the deprecated
    // SecTrustGetCertificateAtIndex. Our floor is macOS 26 so this is always available.
    guard let chain = SecTrustCopyCertificateChain(trust) as? [SecCertificate],
          let leafCert = chain.first else {
        logger.warning("lan-relay-tls: peer trust chain is empty — rejecting")
        return false
    }

    // Export certificate as DER to parse its extensions.
    let certDER = SecCertificateCopyData(leafCert) as Data

    // Parse the Ed25519 fingerprint from the SubjectAltName extension.
    guard let fingerprint = extractEd25519Fingerprint(fromCertDER: certDER) else {
        logger.warning("lan-relay-tls: peer certificate has no Ed25519 fingerprint extension — rejecting")
        return false
    }

    guard knownPeers.contains(fingerprint) else {
        logger.warning("lan-relay-tls: peer fingerprint \(fingerprint.prefix(4).hex, privacy: .public)… not in _fed_peers — rejecting (unpaired peer)")
        return false
    }

    logger.debug("lan-relay-tls: accepted peer with fingerprint \(fingerprint.prefix(4).hex, privacy: .public)…")
    return true
}
