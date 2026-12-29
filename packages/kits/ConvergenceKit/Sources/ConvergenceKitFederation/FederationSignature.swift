// FederationSignature.swift
//
// FederationSignature: Ed25519 verification of a peer's signature.

import Foundation
import Crypto

public enum FederationSignature {
    public static func verify(_ signature: Data, of data: Data, by peerPublicKey: Data) -> Bool {
        guard let publicKey = try? Curve25519.Signing.PublicKey(rawRepresentation: peerPublicKey) else {
            return false
        }
        return publicKey.isValidSignature(signature, for: data)
    }
}
