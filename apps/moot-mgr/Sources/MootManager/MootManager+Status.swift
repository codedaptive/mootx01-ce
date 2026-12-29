// MootManager+Status.swift
//
// The read/status surface: `status(now:recentEventLimit:)`.

import Foundation
import MootProductIdentity
import OSLog
import ObserverSink
import PersistenceKit
import AriaLexiconLib
import CognitionKit
import LatticeLib

extension MootManager {
    // MARK: - Read / status surface

    /// Build a `StatusReport` summarising the store's current contents.
    ///
    /// Groups samples BY DROPBOX and BY ESTATE,
    /// lists the most-recent events, and reports the store's own DB-layer health.
    ///
    /// - Parameters:
    ///   - now: The current time, stamped on the store-health snapshot
    ///     (determinism: the caller owns the clock).
    ///   - recentEventLimit: Maximum number of recent events to include
    ///     (newest first). Defaults to 20.
    /// - Returns: A `StatusReport`.
    /// - Throws: `StorageError` on I/O failure or `ManagerError.notStarted`.
    public func status(now: Date, recentEventLimit: Int = 20) async throws -> StatusReport {
        let store = try requireStore()

        let monitoringEnabled = try await store.isMonitoringEnabled()

        // `countMetrics()` issues a SQL COUNT(*) with no predicate: no rows are decoded.
        // Decoding every metric row does not scale to multi-million-row stores.
        let totalMetrics = try await store.countMetrics()
        let events = try await store.queryEvents(dropboxID: nil)

        // Per-dropbox metric counts: use aggregate queries indexed on dropbox_id
        // instead of loading+decoding every metric row. Driver IDs come from events
        // (bounded by retention; every metric-emitting estate also emits events).
        var dropboxEventCounts: [String: Int] = [:]
        for e in events { dropboxEventCounts[e.dropboxID, default: 0] += 1 }
        let eventDropboxIDs = Array(Set(events.map(\.dropboxID)))
        let metricAggregates = try await store.queryMetricAggregatesByDropbox(
            forDropboxIDs: eventDropboxIDs
        )
        let metricAggByID = Dictionary(
            metricAggregates.map { ($0.dropboxID, $0) },
            uniquingKeysWith: { first, _ in first }
        )
        let dropboxKeys = Set(eventDropboxIDs).union(metricAggByID.keys)
        let byDropbox = dropboxKeys.sorted().map { key in
            GroupCount(
                key: key,
                metricCount: metricAggByID[key]?.metricCount ?? 0,
                eventCount: dropboxEventCounts[key] ?? 0
            )
        }

        // By-estate: counts events by their `estate` field. Metric rows also carry
        // an `estate` tag, but they are not counted in this breakdown.
        var estateEventCounts: [String: Int] = [:]
        for e in events { estateEventCounts[e.estate, default: 0] += 1 }
        let byEstate = estateEventCounts.keys.sorted().map { key in
            GroupCount(key: key, metricCount: 0, eventCount: estateEventCounts[key] ?? 0)
        }

        // Recent events: queryEvents returns oldest-first; take the newest tail
        // and reverse so the report is newest-first.
        let recent = Array(events.suffix(max(0, recentEventLimit)).reversed())

        // Store DB-layer health (the manager's own store, via StorageIntrospection).
        let health = try await store.storageStats(now: now)

        return StatusReport(
            monitoringEnabled: monitoringEnabled,
            totalMetrics: totalMetrics,
            totalEvents: events.count,
            byDropbox: byDropbox,
            byEstate: byEstate,
            recentEvents: recent,
            storeHealth: health
        )
    }
}
