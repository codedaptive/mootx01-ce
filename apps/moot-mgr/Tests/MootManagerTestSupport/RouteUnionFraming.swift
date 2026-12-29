// RouteUnionFraming.swift
//
// A response type RouteUnionFakeDaemon serves; see RouteUnionFakeDaemon.swift.

import Foundation

/// How the fake daemon ends a response body.
enum RouteUnionFraming: Sendable {
    /// Send a Content-Length header with the exact body size.
    case contentLength
    /// Send no Content-Length. The body ends when the daemon closes the connection.
    case closeDelimited
}
