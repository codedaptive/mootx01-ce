// ManagerLaneHTTPResponse.swift
//
// One manager-lane HTTP response, as the transport returns it.

import Foundation

struct ManagerLaneHTTPResponse: Equatable, Sendable {
    let status: Int
    let headers: [String: String]
    let body: Data
}
