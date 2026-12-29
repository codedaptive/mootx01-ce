// PeerIdentity.swift
//
// PeerIdentity: a federation peer's Ed25519 public key. This module does not
// persist or load identity metadata itself.

import Foundation

public struct PeerIdentity: Sendable, Hashable {
    public let publicKey: Data  // 32 bytes Ed25519

    public init(publicKey: Data) {
        self.publicKey = publicKey
    }
}
