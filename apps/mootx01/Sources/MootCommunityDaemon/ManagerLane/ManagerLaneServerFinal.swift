// ManagerLaneServerFinal.swift
//
// The gate's answer to a finished SCRAM-SHA-256 exchange: the server signature and the
// session token.

/// The answer to a finished exchange.
public struct ManagerLaneServerFinal: Sendable, Equatable {
    /// `v=<base64 ServerSignature>`, which moot-mgr checks before it uses the token.
    public let serverFinal: String
    /// The session token: base64url, no padding, of 32 random bytes.
    public let token: String
    /// Seconds until the token's idle expiry.
    public let expiresIn: Int
}
