// LANRelayTLSError.swift — ConvergenceKitFederation
//
// The errors of LANRelay's TLS configuration and identity factory.

import Foundation

// MARK: - LANRelayTLSError

/// Errors produced by LANRelayTLSConfig and LANRelayIdentityFactory.
public enum LANRelayTLSError: Error {
    /// Thrown by `LANRelayIdentityFactory.makeEphemeralIdentity(ed25519Fingerprint:)`,
    /// which is not implemented.
    case notImplemented
    /// P-256 key generation failed (SecKeyCreateRandomKey returned nil).
    case keyGenerationFailed(underlying: CFError?)
    /// Certificate creation from DER bytes failed (SecCertificateCreateWithData returned nil).
    case certificateCreationFailed
    /// SecIdentity could not be formed from the private key + certificate.
    case identityCreationFailed
    /// Cannot export the public key for embedding in the certificate.
    case keyExportFailed
    /// Certificate signing failed.
    case signingFailed(underlying: CFError?)
}
