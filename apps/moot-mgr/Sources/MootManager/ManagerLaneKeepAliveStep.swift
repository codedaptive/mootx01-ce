// ManagerLaneKeepAliveStep.swift
//
// What the manager-lane keep-alive does after a check (S-555 item 5): wait the
// given seconds and check again, or stop until the user asks.

/// The keep-alive's next step after one outcome.
enum ManagerLaneKeepAliveStep: Equatable, Sendable {
    /// Check again after this many seconds.
    case wait(seconds: Int)
    /// No automatic check until the user runs a lane verb.
    case stop
}
