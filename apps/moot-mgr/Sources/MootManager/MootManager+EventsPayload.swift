// MootManager+EventsPayload.swift
//
// The `GET /api/events` payload builder.

import Foundation
import MootProductIdentity
import OSLog
import ObserverSink
import PersistenceKit
import AriaLexiconLib
import CognitionKit
import LatticeLib

extension MootManager {
    /// Build the `GET /api/events` payload: the most-recent events, newest first.
    ///
    /// - Parameter limit: Maximum events to include (newest first). Default 100.
    /// - Returns: An `EventsPayload`.
    /// - Throws: `StorageError` / `ManagerError.notStarted`.
    public func eventsPayload(limit: Int = 100) async throws -> EventsPayload {
        let store = try requireStore()
        let events = try await store.queryEvents(dropboxID: nil)
        let recent = Array(events.suffix(max(0, limit)).reversed())
        return EventsPayload(events: recent.map(Self.projectEvent))
    }
}
