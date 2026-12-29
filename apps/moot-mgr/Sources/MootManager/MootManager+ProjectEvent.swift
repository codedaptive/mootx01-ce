// MootManager+ProjectEvent.swift
//
// The metadata-only wire projection of an event row.

import Foundation
import MootProductIdentity
import OSLog
import ObserverSink
import PersistenceKit
import AriaLexiconLib
import CognitionKit
import LatticeLib

extension MootManager {
    /// Project an `EventRow` to its metadata-only wire payload.
    /// Centralised so the SSE path and the snapshot path emit identical shapes.
    /// An empty `rowIDStr` projects to nil so the wire carries null, never ""
    /// (drawer-id wire contract).
    static func projectEvent(_ e: EventRow) -> EventPayload {
        EventPayload(
            ts: iso8601String(from: e.ts),
            kind: e.kind,
            nounType: e.nounType,
            estate: e.estate,
            dropbox: e.dropboxID,
            drawerId: e.rowIDStr.isEmpty ? nil : e.rowIDStr
        )
    }
}
