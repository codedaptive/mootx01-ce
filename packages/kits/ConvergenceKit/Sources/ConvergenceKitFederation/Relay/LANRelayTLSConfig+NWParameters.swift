// LANRelayTLSConfig+NWParameters.swift — ConvergenceKitFederation
//
// LANRelayTLSConfig.makeNWParameters(): TLS with the local identity and the pinned-peer verify block.

import Foundation
import MootProductIdentity
@preconcurrency import Security
import Network
import os

private let logger = Logger(
    subsystem: MootProductIdentity.Logging.subsystem,
    category: "LANRelayTLS"
)

extension LANRelayTLSConfig {
    // MARK: NWParameters

    /// Build `NWParameters` for use with NWListener and NWConnection.
    ///
    /// Configures:
    ///   - TLS using the self-signed P-256 identity (presented to peers on connect).
    ///   - A custom `sec_protocol_options_set_verify_block` that:
    ///       1. Extracts the peer's leaf certificate from SecTrust.
    ///       2. Parses the Ed25519 fingerprint from the certificate's SAN extension.
    ///       3. Accepts the connection iff the fingerprint is in `knownPeers`.
    ///
    /// The verify block fires on BOTH sides (listener verifies connector; connector
    /// verifies listener). Both directions are identity-pinned.
    public func makeNWParameters() -> NWParameters {
        let peers = knownPeers
        let capturedIdentity = localIdentity

        let tlsOptions = NWProtocolTLS.Options()

        // 1. Present the local P-256 identity to the peer during TLS handshake.
        guard let secIdentityRef = sec_identity_create(capturedIdentity) else {
            logger.error("lan-relay-tls: sec_identity_create returned nil — identity may be incomplete")
            return NWParameters(tls: tlsOptions, tcp: NWProtocolTCP.Options())
        }
        sec_protocol_options_set_local_identity(
            tlsOptions.securityProtocolOptions,
            secIdentityRef
        )

        // 2. Custom verify block — accept only peers in _fed_peers.
        //    The block replaces the default chain verifier (self-signed certs would
        //    otherwise be rejected). It extracts the Ed25519 fingerprint from the
        //    peer's SAN extension and checks it against `knownPeers`.
        sec_protocol_options_set_verify_block(
            tlsOptions.securityProtocolOptions,
            { _, trust, complete in
                let secTrust = sec_trust_copy_ref(trust).takeRetainedValue()
                complete(verifyPeerCertificate(secTrust, against: peers))
            },
            .global(qos: .userInitiated)
        )

        return NWParameters(tls: tlsOptions, tcp: NWProtocolTCP.Options())
    }
}
