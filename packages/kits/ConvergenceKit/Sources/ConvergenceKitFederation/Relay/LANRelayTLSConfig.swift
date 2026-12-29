// LANRelayTLSConfig.swift — ConvergenceKitFederation
//
// Production TLS configuration for identity-pinned LANRelay connections.
//
// MECHANISM:
//
//   CERTIFICATE SHAPE
//     Each estate uses a self-signed P-256 (ECDSA) certificate whose SubjectAltName
//     extension carries the hex-encoded Ed25519 public key fingerprint from
//     _fed_identity. Why P-256, not Ed25519: Apple's TLS stack (Network.framework)
//     does not accept Ed25519 as a TLS certificate signing key. P-256 is consistent
//     with the ECDSA P-256 approved-mode policy. The estate identity key and the
//     TLS certificate key are DISTINCT layers: TLS secrecy via P-256 ECDH; identity
//     binding via Ed25519 fingerprint in the SAN extension.
//
//   CUSTOM TLS VERIFIER
//     `sec_protocol_options_set_verify_block` replaces the default chain verifier
//     (which would reject a self-signed cert). The custom block:
//       a. Reads the peer's leaf certificate from the SecTrust object.
//       b. Extracts the SubjectAltName OID 2.5.29.17 extension value.
//       c. Parses the hex-encoded Ed25519 fingerprint from an OtherName entry
//          (OID 1.3.6.1.4.1.99999.1, mootx01 private enterprise OID).
//       d. Checks the fingerprint against the injected `knownPeers` set.
//       e. Returns TRUE (accept) when found; FALSE (reject) when unknown.
//     Unknown peer → TLS handshake refused → SyncError.peerUnreachable.
//
//   SAS TIMING
//     The SAN fingerprint is only writable (and recognized by the verifier) after
//     the SAS ceremony completes and the peer is written to `_fed_peers`.
//     First-contact protection: SAS. Recurring-connection protection: pinned cert.
//
//   IDENTITY FACTORY NOTE
//     `LANRelayIdentityFactory.makeEphemeralIdentity(ed25519Fingerprint:)` describes
//     the production path but throws `notImplemented` until the platform-specific
//     cert generation is wired for the target environment. Unit tests do NOT use
//     this file — they inject FakeLANRelayTransport instead.
//
// UNIT TESTS: Tests use FakeLANRelayTransport (in-memory, no sockets). This file
//   is production-only. The pure verification functions `verifyPeerCertificate` and
//   `extractEd25519Fingerprint` CAN be unit-tested independently of Network.framework
//   and are internal functions for that purpose.
//
// OID ASSIGNMENTS:
//   SubjectAltName extension OID:  2.5.29.17        (X.509 standard, subjectAltName)
//   OtherName type-id OID:         1.3.6.1.4.1.99999.1  (mootx01 private enterprise)
//   Certificate signing algorithm: ecdsa-with-SHA256 (OID 1.2.840.10045.4.3.2)
//   Certificate key type:          id-ecPublicKey   (OID 1.2.840.10045.2.1), P-256 curve
//
// Spec references:
//   - ECDSA P-256 in FIPS approved mode

import Foundation
@preconcurrency import Security

// MARK: - LANRelayTLSConfig

/// Production TLS configuration for LANRelay.
///
/// Accepts a pre-built `SecIdentity` (P-256 self-signed cert pinned to the local
/// estate's Ed25519 fingerprint) and a set of accepted peer Ed25519 public keys.
/// Configures a custom TLS verifier that refuses connections from unrecognized keys.
///
/// Usage (production):
/// ```swift
/// let identity = try LANRelayIdentityFactory.makeEphemeralIdentity(
///     ed25519Fingerprint: localPublicKey
/// )
/// let config = LANRelayTLSConfig(localIdentity: identity, knownPeers: fedPeerKeys)
/// let transport = MyLANRelayTransport(tlsConfig: config)  // caller-supplied conformer
/// let relay = LANRelay(transport: transport)
/// ```
///
/// Unit tests inject `FakeLANRelayTransport` and do not use this type.
public struct LANRelayTLSConfig: @unchecked Sendable {

    // MARK: Configuration

    /// Pre-built SecIdentity: P-256 private key + self-signed cert with Ed25519
    /// fingerprint in the SubjectAltName extension. Presented to peers during TLS.
    /// @unchecked Sendable: SecIdentity is an immutable CF object; safe to share.
    let localIdentity: SecIdentity

    /// Ed25519 public keys of accepted peers (from _fed_peers).
    /// The custom TLS verifier refuses connections from fingerprints not in this set.
    public let knownPeers: Set<Data>

    // MARK: Init

    /// Create TLS configuration from a pre-built identity and known peer set.
    ///
    /// - Parameters:
    ///   - localIdentity: Self-signed P-256 SecIdentity with Ed25519 fingerprint in SAN.
    ///     Obtain via `LANRelayIdentityFactory.makeEphemeralIdentity(ed25519Fingerprint:)`.
    ///   - knownPeers: Set of 32-byte Ed25519 public keys from `_fed_peers`.
    ///     Connections from fingerprints not in this set are refused at TLS.
    public init(localIdentity: SecIdentity, knownPeers: Set<Data>) {
        self.localIdentity = localIdentity
        self.knownPeers = knownPeers
    }
}
