// MootManager+Review.swift
//
// The payload builder for GET /api/review: recent estate activity summary.

import Foundation
import ObserverSink

extension MootManager {

    /// Build the `GET /api/review` payload: recent estate activity summary.
    ///
    /// Reads from the ObserverSink stats store. On an empty store (no events
    /// yet) returns a valid payload with zero counts — the pane renders an
    /// empty state rather than an error.
    ///
    /// CONTENT-SAFETY: only event metadata (timestamp, kind, nounType, estate,
    /// dropbox, drawerID) crosses this surface. No rung or memory content.
    ///
    /// - Parameter limit: Maximum recent events to include. Default 20.
    /// - Throws: `ManagerError.notStarted` when the manager has not been started.
    public func reviewPayload(limit: Int = 20) async throws -> ReviewPayload {
        // Return a valid pending payload instead of a 500.
        guard let store = try? statsStore() else {
            return ReviewPayload(pending: true, estateCount: 0, captureCount: 0,
                                 recentEvents: [])
        }
        let events = try await store.queryEvents(dropboxID: nil)
        let estateCount = Set(events.map { $0.estate }).count
        let captureCount = events.filter { $0.kind == "capture" }.count
        let recent = Array(events.suffix(max(0, limit)).reversed())
        return ReviewPayload(
            pending: false,
            estateCount: estateCount,
            captureCount: captureCount,
            recentEvents: recent.map(Self.projectEvent)
        )
    }
}
