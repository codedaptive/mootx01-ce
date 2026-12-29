// RouteUnionDaemonResponse.swift
//
// A response type RouteUnionFakeDaemon serves; see RouteUnionFakeDaemon.swift.

import Foundation

/// One canned response from RouteUnionFakeDaemon.
struct RouteUnionDaemonResponse: Sendable {
    var status: Int
    var headers: [String: String] = [:]
    var body: Data = Data()
    var framing: RouteUnionFraming = .contentLength
    var trickle: RouteUnionTrickle? = nil
}
