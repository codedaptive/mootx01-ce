// RouteUnionLifecycle.swift
//
// The accept-loop state of RouteUnionFakeDaemon.

import Foundation

/// The accept loop runs while `running`. `stop()` moves it to `stopping`, and the loop
/// exits on its next poll.
enum RouteUnionLifecycle: Sendable {
    case running
    case stopping
}
