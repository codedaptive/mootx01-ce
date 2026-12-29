// ManagerLaneKeepAliveStatus.swift
//
// The last manager-lane outcome moot-mgr knows, from its own automatic check or
// from the user's latest lane verb, as `GET /api/lane` serves it.

import Foundation

/// The latest lane outcome and when it was taken. `outcome` and `checkedAt` are
/// nil until the first check or verb; `automatic` is false while the automatic
/// check is stopped (after `daemon_not_verified`, or a `finish` that failed before
/// the server signature checked) until the user asks.
struct ManagerLaneKeepAliveStatus: Equatable, Sendable {
    let outcome: ManagerLaneOutcome?
    let checkedAt: Date?
    let automatic: Bool
}
