// ReviewPayload.swift
//
// Wire type for GET /api/review (its builder is MootManager+Review.swift).
//
// The Review pane surfaces a high-level summary of recent estate activity
// from the ObserverSink stats store — estate count, capture count, and a
// short event feed. Metadata only; no rung or memory content crosses this
// surface (MOOT_MGR SPEC §13, GET /api/review; HTTPReadAPI.swift SECURITY BOUNDARY).

import Foundation
import ObserverSink

// MARK: - ReviewPayload (GET /api/review)

/// Summary of recent estate activity for the Review dashboard pane.
///
/// Metadata only — no rung or memory content.
public struct ReviewPayload: Encodable, Sendable {
    /// True when the manager has not been started (store unavailable).
    public let pending: Bool
    /// Count of distinct estates that have emitted events.
    public let estateCount: Int
    /// Total capture-kind events in the store.
    public let captureCount: Int
    /// Recent events, newest first, capped at `limit` (default 20).
    public let recentEvents: [EventPayload]

    public init(pending: Bool, estateCount: Int, captureCount: Int,
                recentEvents: [EventPayload]) {
        self.pending = pending
        self.estateCount = estateCount
        self.captureCount = captureCount
        self.recentEvents = recentEvents
    }
}
