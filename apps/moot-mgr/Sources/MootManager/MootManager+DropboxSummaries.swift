// MootManager+DropboxSummaries.swift
//
// The per-dropbox summaries (metric count, event count, last seen) for `GET /api/server`.

import Foundation
import ObserverSink

extension MootManager {
    /// Build one summary per dropbox seen in the events. The metric aggregates only
    /// fill in each summary's metric count and last metric time.
    ///
    /// - Parameters:
    ///   - store: The opened stats store.
    ///   - events: Every event row (as `queryEvents(dropboxID: nil)` returns them).
    /// - Returns: The summaries, sorted by dropbox id.
    /// - Throws: `StorageError` from the aggregates query.
    func dropboxSummaries(store: StatsStore, events: [EventRow]) async throws -> [DropboxSummaryPayload] {
        // --- Per-dropbox summaries for the Connects tab and Overview observers panel ---
        //
        // `queryMetricAggregatesByDropbox` issues one indexed COUNT(*) plus one
        // LIMIT 1 projected ts-column read per dropbox, avoiding a full-table scan.
        //
        // Driver IDs come from events (already in memory, bounded by retention).
        // Every metric-emitting estate also emits events, so event-derived IDs
        // cover all active estates for the per-dropbox summary panel.
        var metricCountByDropbox: [String: Int] = [:]
        var lastMetricTsByDropbox: [String: Date] = [:]
        let payloadDropboxIDs = Array(Set(events.map(\.dropboxID)))
        let payloadAggregates = try await store.queryMetricAggregatesByDropbox(
            forDropboxIDs: payloadDropboxIDs
        )
        for agg in payloadAggregates {
            metricCountByDropbox[agg.dropboxID] = agg.metricCount
            // lastMetricTs is ISO-8601 TEXT; parse to Date for the lastSeen comparison below.
            if let ts = agg.lastMetricTs, let d = Self.iso8601Date(from: ts) {
                lastMetricTsByDropbox[agg.dropboxID] = d
            }
        }
        var eventCountByDropbox: [String: Int] = [:]
        var lastEventTsByDropbox: [String: Date] = [:]
        for e in events {
            eventCountByDropbox[e.dropboxID, default: 0] += 1
            if let prev = lastEventTsByDropbox[e.dropboxID] {
                if e.ts > prev { lastEventTsByDropbox[e.dropboxID] = e.ts }
            } else {
                lastEventTsByDropbox[e.dropboxID] = e.ts
            }
        }
        let allDropboxIDs = Set(payloadDropboxIDs).union(Set(eventCountByDropbox.keys))
        return allDropboxIDs.sorted().map { id in
            let lastMetric = lastMetricTsByDropbox[id]
            let lastEvent  = lastEventTsByDropbox[id]
            // Pick the more-recent of the metric and event timestamps for last-seen.
            let lastSeen: Date?
            switch (lastMetric, lastEvent) {
            case let (m?, e?) where m > e: lastSeen = m
            case let (_, e?):              lastSeen = e
            case let (m?, _):              lastSeen = m
            case (nil, nil):               lastSeen = nil
            }
            return DropboxSummaryPayload(
                name: id,
                metricCount: metricCountByDropbox[id] ?? 0,
                eventCount: eventCountByDropbox[id] ?? 0,
                lastSeenISO: lastSeen.map { Self.iso8601String(from: $0) }
            )
        }
    }
}
