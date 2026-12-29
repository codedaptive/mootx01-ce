// ManagerLaneVerifier.swift
//
// The manager lane's SCRAM verifier record. The daemon never sees the password; it stores
// only the verifier (algorithm, iterations, salt, StoredKey, ServerKey).

import Foundation

/// What the daemon keeps in place of the manager lane password: a SCRAM-SHA-256 verifier.
public struct ManagerLaneVerifier: Codable, Sendable, Equatable {
    /// Always `ManagerLaneKDF.algorithm`.
    public let algorithm: String
    public let iterations: Int
    /// `ManagerLaneKDF.saltByteCount` bytes.
    public let salt: Data
    /// `SHA-256(ClientKey)`, `ManagerLaneKDF.keyByteCount` bytes.
    public let storedKey: Data
    /// `HMAC(SaltedPassword, "Server Key")`, `ManagerLaneKDF.keyByteCount` bytes.
    public let serverKey: Data

    public init(algorithm: String, iterations: Int, salt: Data, storedKey: Data, serverKey: Data) {
        self.algorithm = algorithm
        self.iterations = iterations
        self.salt = salt
        self.storedKey = storedKey
        self.serverKey = serverKey
    }
}
