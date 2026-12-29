// HTTPRequest.swift
//
// The parsed HTTP/1.1 request value: its fields, `isBodyTruncated`, `headerOWS`, the
// convenience accessor `origin`, and the `wantsEventStream` rule. The `bearerToken`
// accessor is in HTTPRequest+BearerToken.swift; HTTPRequest+ParseHead.swift parses a
// head already read; HTTPRequest+ReadOutcome.swift reads the request from a socket and
// HTTPRequest+Read.swift wraps it; the buffered response is in the HTTPResponse*.swift files and SSE framing in SSEStream.swift.
//
// The wire layer uses NO external HTTP package (no SwiftNIO): a small,
// purpose-built parser, as the zero-dependency rule requires. It is NOT a
// general-purpose HTTP server.
//
// AUTH-FREE INVARIANT (LOOPBACKHTTP_SPEC §6): no token, Origin, or OAuth decision
// lives in the HTTPRequest, HTTPResponse or SSEStream files. `HTTPRequest` exposes `bearerToken`/`origin` as read-only
// conveniences; the consumer decides to accept or reject, above the transport.

import Foundation

/// A parsed HTTP/1.1 request: method, path, headers, the declared Content-Length, and
/// an optional body.
public struct HTTPRequest: Sendable {
    public let method: String
    /// The path WITHOUT the query string (query is parsed into `query`).
    public let path: String
    /// Raw query string after '?', or "" if none.
    public let query: String
    public let headers: [String: String]
    public let body: Data
    /// The Content-Length the client declared, or 0 when the header is absent or declares
    /// 0. An invalid or differing repeated Content-Length refuses the request, so it never
    /// reaches this field. This is the declared length, not `body.count`: a body capped
    /// at `maxBodyBytes`, or cut short by EOF, holds fewer bytes than this. Compare the
    /// two through `isBodyTruncated`.
    public let contentLength: Int

    /// Build a request. `contentLength` defaults to 0 (no declared body length). A
    /// caller that passes a larger value gets `isBodyTruncated` true whenever `body` is
    /// shorter.
    public init(
        method: String,
        path: String,
        query: String,
        headers: [String: String],
        body: Data,
        contentLength: Int = 0
    ) {
        self.method = method
        self.path = path
        self.query = query
        self.headers = headers
        self.body = body
        self.contentLength = contentLength
    }

    /// True when the body held here is shorter than the declared `contentLength`: the
    /// read capped it at `maxBodyBytes`, or the peer closed before sending all of it.
    /// The body is returned as read either way. A consumer that must not act on a
    /// partial body replies 413 on it.
    public var isBodyTruncated: Bool { contentLength > body.count }

    /// RFC 9110 OWS is SP and HTAB only (S-672): the characters trimmed from header values
    /// and the Bearer token. A header line that starts with one is refused (RFC 9112 §5.2);
    /// one in a field name is refused by the token rule.
    public static let headerOWS = CharacterSet(charactersIn: " \t")

    /// The Origin header value, or nil. Convenience only: the accept/reject decision is the consumer's, never this library's.
    public var origin: String? { headers["origin"] }

    /// Whether the client asked for the SSE event stream (Accept header or
    /// the `?stream=1` query flag). The `?stream=1` flag is a consumer
    /// convenience (moot-mgr's dashboard sets it); a consumer that doesn't use it
    /// simply relies on the Accept header.
    ///
    /// BROWSER ORIGIN NOTE (LOOPBACKHTTP_SPEC §6). A cross-origin GET needs no CORS
    /// preflight, so a page on another origin can send one to a loopback listener. It
    /// cannot read the response unless the listener returns CORS headers, so the
    /// cross-origin GET is not the data-read route. The route that reads data is DNS
    /// rebinding: a hostile name resolves to 127.0.0.1, the browser treats the request
    /// as same-origin, and usually sends no `Origin` header. This library checks
    /// neither `Host` nor `Origin`. A consumer that serves HTTP to browsers MUST refuse
    /// a present non-loopback `Host` before routing or SSE upgrade. It MUST refuse a
    /// non-loopback `Origin` on SSE, on sensitive reads and on every state-changing
    /// method. It MUST never return `Access-Control-Allow-Origin` for a non-loopback
    /// origin.
    public var wantsEventStream: Bool {
        if let accept = headers["accept"], accept.contains("text/event-stream") { return true }
        // Use exact parameter matching rather than substring containment.
        // `query.contains("stream=1")` would match "stream=10", "mystream=1",
        // or "x=stream=1", incorrectly triggering SSE mode for unrelated requests.
        let params = query.split(separator: "&", omittingEmptySubsequences: true)
        return params.contains(where: { $0 == "stream=1" })
    }
}
