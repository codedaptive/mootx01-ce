// LocalIdentity.swift
//
// Per-estate Ed25519 keypair. LocalIdentity() generates an in-memory
// keypair; init(privateKeyBytes:) restores from caller-supplied bytes.
// This module does not persist or load identity metadata itself.

import Foundation
import Crypto

public struct LocalIdentity: Sendable {
    public let privateKey: Curve25519.Signing.PrivateKey
    public let publicKey: Data

    public init() {
        let key = Curve25519.Signing.PrivateKey()
        self.privateKey = key
        self.publicKey = key.publicKey.rawRepresentation
    }

    public init(privateKeyBytes: Data) throws {
        let key = try Curve25519.Signing.PrivateKey(rawRepresentation: privateKeyBytes)
        self.privateKey = key
        self.publicKey = key.publicKey.rawRepresentation
    }

    public func sign(_ data: Data) throws -> Data {
        try privateKey.signature(for: data)
    }
}
