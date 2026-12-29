// FirstPartyAuthenticatedRequest.swift
import Foundation

/// The result of authenticating one request.
public struct FirstPartyAuthenticatedRequest: Sendable, Equatable {
    /// The verified session identifier.
    public let sessionIdentifier: [UInt8]
    /// The verified, replay-checked sequence. The response MAC must use it.
    public let sequence: UInt64
    /// The exact body, verified by the request MAC.
    public let body: Data
    /// Authority copied from the verified session record.
    public let restrictsRecallToExportable: Bool
}
