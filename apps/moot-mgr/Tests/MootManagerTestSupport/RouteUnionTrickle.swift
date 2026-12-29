// RouteUnionTrickle.swift
//
// A response type RouteUnionFakeDaemon serves; see RouteUnionFakeDaemon.swift.

import Foundation

/// R-190: twelve 400 ms gaps exceed the total budget, not the idle timeout.
enum RouteUnionTrickle: Sendable {
    case headers
    case body
}
