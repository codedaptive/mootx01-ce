// ManagerLaneServerFirst.swift
//
// The gate's answer to the first step of the SCRAM-SHA-256 exchange.

/// The answer to `startExchange`.
public struct ManagerLaneServerFirst: Sendable, Equatable {
    /// The exchange id: base64url, no padding, of 16 random bytes.
    public let exchange: String
    /// `r=<client nonce><server nonce>,s=<base64 salt>,i=<iterations>`.
    public let serverFirst: String
}
