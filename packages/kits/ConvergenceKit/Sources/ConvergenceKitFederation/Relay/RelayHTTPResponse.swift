// RelayHTTPResponse.swift — ConvergenceKitFederation
//
// RelayHTTPResponse: one response through the RelayHTTPTransport seam.

import Foundation

// MARK: - RelayHTTPResponse

/// A synchronous HTTP response from the relay server.
public struct RelayHTTPResponse: Sendable {
    /// HTTP status code (e.g. 200, 202, 404).
    public let statusCode: Int
    /// Response body bytes. Empty when the server returned no body.
    public let body: Data

    public init(statusCode: Int, body: Data) {
        self.statusCode = statusCode
        self.body = body
    }
}
