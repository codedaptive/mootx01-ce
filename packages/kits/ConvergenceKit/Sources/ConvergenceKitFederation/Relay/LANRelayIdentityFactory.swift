// LANRelayIdentityFactory.swift — ConvergenceKitFederation
//
// The factory for LANRelay's self-signed P-256 SecIdentity (not implemented: it throws).

import Foundation
@preconcurrency import Security

// MARK: - LANRelayIdentityFactory

/// Factory for the self-signed P-256 `SecIdentity` used by LANRelay. It is not
/// implemented: `makeEphemeralIdentity` throws `LANRelayTLSError.notImplemented`.
///
/// Design: the identity is ephemeral (new private key on every process start) and NOT
/// added to the user's persistent keychain. The TLS session's confidentiality
/// derives from the ephemeral P-256 key; the estate identity binding derives from
/// the Ed25519 fingerprint embedded in the certificate's SubjectAltName extension.
///
/// IMPLEMENTATION NOTE (absent):
///   The missing path requires:
///     1. `SecKeyCreateRandomKey` → P-256 private key
///     2. Build DER certificate (self-signed, SAN with Ed25519 fingerprint)
///        per the certificate shape in the LANRelayTLSConfig.swift file header (CERTIFICATE SHAPE).
///        SAN OtherName type-id: 1.3.6.1.4.1.99999.1, value: UTF8String(hexFingerprint).
///     3. `SecCertificateCreateWithData` → SecCertificate from DER bytes
///     4. Form SecIdentity via temporary keychain import (macOS) or PKCS12 import (iOS):
///        - macOS: `SecKeychainCreate` temporary keychain + `SecItemAdd` + identity query
///        - iOS/macOS: build minimal PKCS12 container, `SecPKCS12Import` to extract identity
///        Platform-specific wiring belongs in the transport's setup code.
///   Absent: platform-specific identity assembly.
public enum LANRelayIdentityFactory {

    /// Generate an ephemeral self-signed P-256 SecIdentity embedding the given
    /// Ed25519 public key fingerprint in the certificate's SubjectAltName extension.
    ///
    /// - Parameter ed25519Fingerprint: 32-byte Ed25519 public key (from _fed_identity).
    ///   Hex-encoded (64 chars) in the SAN OtherName value.
    /// - Returns: An ephemeral SecIdentity for use with `LANRelayTLSConfig`.
    /// - Throws: `LANRelayTLSError.notImplemented`. The platform-specific cert
    ///   assembly is absent; see the implementation note on `LANRelayIdentityFactory`.
    public static func makeEphemeralIdentity(ed25519Fingerprint: Data) throws -> SecIdentity {
        // Not implemented. Absent steps, in the order the assembly needs them:
        //   1. SecKeyCreateRandomKey(kSecAttrKeyTypeECSecPrimeRandom, 256-bit) → P-256 key
        //   2. Build DER certificate with Ed25519 fingerprint in SAN OtherName (see the LANRelayTLSConfig.swift file header)
        //   3. SecCertificateCreateWithData → SecCertificate
        //   4. Form SecIdentity via platform-appropriate import path (see the implementation note on LANRelayIdentityFactory)
        //
        // The custom verifier (verifyPeerCertificate + extractEd25519Fingerprint) is
        // implemented and unit-testable. Only the identity generation is absent.
        throw LANRelayTLSError.notImplemented
    }
}
