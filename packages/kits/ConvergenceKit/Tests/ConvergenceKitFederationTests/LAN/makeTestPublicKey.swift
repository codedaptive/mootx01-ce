// makeTestPublicKey.swift — ConvergenceKitFederationTests
//
// Test helper shared by the LANDiscovery suites: a fresh Ed25519 public key.

import Foundation
import Crypto

/// Generate a fresh random Ed25519 public key. Not secret — for testing only.
func makeTestPublicKey() -> Data {
    Curve25519.Signing.PrivateKey().publicKey.rawRepresentation
}
