// RelayHTTPRequest.swift — ConvergenceKitFederation
//
// RelayHTTPRequest: one request through the RelayHTTPTransport seam.

import Foundation

// MARK: - RelayHTTPRequest

/// A single synchronous HTTP request for the hosted relay wire protocol.
public struct RelayHTTPRequest: Sendable {
    /// HTTP method: "GET" or "POST".
    public let method: String
    /// Fully-qualified endpoint URL including path and query parameters.
    public let url: URL
    /// HTTP headers to include on the request.
    public let headers: [String: String]
    /// Body bytes for POST requests; nil for GET.
    public let body: Data?

    public init(method: String, url: URL, headers: [String: String], body: Data? = nil) {
        self.method = method
        self.url = url
        self.headers = headers
        self.body = body
    }
}
