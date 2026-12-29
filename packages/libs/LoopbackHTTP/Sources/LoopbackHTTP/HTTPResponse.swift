// HTTPResponse.swift
//
// The buffered HTTP/1.1 response value and its convenience constructors.
//
// The response is a value (status + headers + body) the CALLER composes, not a
// closed set of consumer-specific cases (LOOPBACKHTTP_SPEC §5).
// The MOOTx01 HTTP listeners share this one contract.

import Foundation

/// A buffered HTTP/1.1 response the caller composes: a status code, headers, and
/// a body. The library writes the wire bytes (`send(fd:)`); the caller decides
/// what the response means. Convenience constructors cover the common shapes
/// without making them the only shapes.
public struct HTTPResponse: Sendable {
    public var status: Int
    public var headers: [String: String]
    public var body: Data

    public init(status: Int, headers: [String: String] = [:], body: Data = Data()) {
        self.status = status
        self.headers = headers
        self.body = body
    }

    /// A JSON response with the given status and body.
    public static func json(status: Int, body: Data) -> HTTPResponse {
        HTTPResponse(status: status, headers: ["Content-Type": "application/json"], body: body)
    }

    /// A 200 static asset with its own content-type. `Cache-Control: no-store`
    /// tells browsers and caches not to store the response, so a client that honours
    /// it fetches the asset again after a redeploy instead of serving a stored copy.
    public static func asset(contentType: String, body: Data) -> HTTPResponse {
        HTTPResponse(
            status: 200,
            headers: ["Content-Type": contentType, "Cache-Control": "no-store"],
            body: body
        )
    }

    /// A 404 with a small JSON body.
    public static var notFound: HTTPResponse {
        HTTPResponse(status: 404, headers: ["Content-Type": "application/json"], body: Data(#"{"error":"not_found"}"#.utf8))
    }
}
