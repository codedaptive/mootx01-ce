// ManagerLaneHTTPRequest.swift
//
// One manager-lane HTTP request, as the transport sends it.

import Foundation

/// One POST to 127.0.0.1:`port`.
struct ManagerLaneHTTPRequest: Equatable, Sendable {
    let port: UInt16
    let path: String
    let headers: [String: String]
    let body: Data
    /// The most reply body bytes the transport reads (`ManagerLaneReplyCap`): a
    /// JSON-RPC call's reply takes `callLimit`, every other request `limit`.
    var replyLimit: Int = ManagerLaneReplyCap.limit
}
