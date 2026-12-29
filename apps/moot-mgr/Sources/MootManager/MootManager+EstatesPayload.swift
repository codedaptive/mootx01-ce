// MootManager+EstatesPayload.swift
//
// The `GET /api/estates` payload builder.

import Foundation
import MootProductIdentity
import OSLog
import ObserverSink
import PersistenceKit
import AriaLexiconLib
import CognitionKit
import LatticeLib

extension MootManager {
    /// Build the `GET /api/estates` payload: per-estate event rollups with queue stats.
    ///
    /// Event counts are derived from the event-level estate tag. Queue and gate
    /// metrics are read from the latest queue.* and locuskit.gate.* metric samples,
    /// keyed by the `estate` tag. When no samples exist for an estate, `queue` is nil.
    ///
    /// - Returns: An `EstatesPayload`, estates sorted by id.
    /// - Throws: `StorageError` / `ManagerError.notStarted`.
    public func estatesPayload() async throws -> EstatesPayload {
        let store = try requireStore()
        // queryEvents returns oldest-first; the per-estate last-event timestamp
        // is therefore the timestamp of the LAST row seen for each estate.
        let events = try await store.queryEvents(dropboxID: nil)
        var counts: [String: Int] = [:]
        var lastTs: [String: Date] = [:]
        for e in events {
            counts[e.estate, default: 0] += 1
            // Keep the maximum ts per estate (events arrive oldest-first, but
            // take the max explicitly so the result is order-independent).
            if let prev = lastTs[e.estate] {
                if e.ts > prev { lastTs[e.estate] = e.ts }
            } else {
                lastTs[e.estate] = e.ts
            }
        }

        // Only the LATEST sample per queue metric is needed for each dropbox, not
        // every historical row. A `WHERE name IN (...)` filter would still full-scan
        // a multi-million-row metric_samples table when the flooded names are the
        // queue.* names, so the query issues one indexed lookup per (name, dropboxID)
        // pair returning at most one row: 8 names × N dropboxes = at most 8N rows
        // regardless of table size, each seeking idx_metric_samples_dropbox_name_ts
        // (dropbox_id, name, ts) with a ts-descending LIMIT 1 (O(log n) per query).
        let queueMetricNames: Set<String> = [
            "queue.depth", "queue.drain_count", "queue.idle_nonempty",
            "queue.latency_p50_ms", "queue.latency_p95_ms",
            "queue.head_of_line_age_s",
            "locuskit.gate.admit_count", "locuskit.gate.reject_count",
        ]
        // Restrict to the dropboxIDs seen in the event stream — same set of
        // dropboxes that report queue metrics. Unknown dropboxes produce no rows.
        let queueDropboxIDs = Array(Set(events.map(\.dropboxID)).sorted().prefix(Self.maxDropboxIDsPerQuery))
        let queueMetrics = try await store.queryLatestMetricsByNamesAndDropboxes(
            queueMetricNames, dropboxIDs: queueDropboxIDs
        )

        // Group by (estate, metric-name): keep the most-recent sample per key.
        struct QKey: Hashable { let estate: String; let metric: String }
        var latest: [QKey: MetricRow] = [:]
        for m in queueMetrics {
            let est = m.tags["estate"] ?? "unknown"
            let key = QKey(estate: est, metric: m.name)
            if let prev = latest[key] {
                if m.ts > prev.ts { latest[key] = m }
            } else {
                latest[key] = m
            }
        }

        // Build a QueueStats for each estate that has any queue metric samples.
        func latestValue(estate: String, metric: String) -> Double? {
            latest[QKey(estate: estate, metric: metric)].map { $0.value }
        }

        let rollups = counts.keys.sorted().map { id -> EstatePayload in
            // Build QueueStats only when at least one queue sample exists for this estate.
            let hasQueueData = queueMetricNames.contains { latestValue(estate: id, metric: $0) != nil }
            let queueStats: QueueStats? = hasQueueData ? QueueStats(
                depth: latestValue(estate: id, metric: "queue.depth"),
                drainCount: latestValue(estate: id, metric: "queue.drain_count"),
                idleNonempty: latestValue(estate: id, metric: "queue.idle_nonempty").map { $0 > 0 },
                latencyP50Ms: latestValue(estate: id, metric: "queue.latency_p50_ms"),
                latencyP95Ms: latestValue(estate: id, metric: "queue.latency_p95_ms"),
                headOfLineAgeS: latestValue(estate: id, metric: "queue.head_of_line_age_s"),
                gateAdmitCount: latestValue(estate: id, metric: "locuskit.gate.admit_count"),
                gateRejectCount: latestValue(estate: id, metric: "locuskit.gate.reject_count")
            ) : nil
            return EstatePayload(
                id: id,
                eventCount: counts[id] ?? 0,
                lastEventTs: lastTs[id].map { Self.iso8601String(from: $0) },
                queue: queueStats
            )
        }
        // Proxy ARIA_MCP's hosted estate list for HTTPReadAPI to union with its
        // local admin rows. The whole daemon entry wins a UUID collision. Both
        // ports refuse non-200 (including 3xx) and bodies reaching the 10 MiB cap.
        // Only body bytes count. Refusal, transport, or decode failure leaves admin nil
        // so the route keeps the local section unchanged.
        var ariaAdmin: EstateAdminPayload? = nil
        if let url = URL(string: daemonBase + "/api/admin/estates") {
            do {
                let data = try await Self.fetchARIAData(from: url)
                ariaAdmin = try JSONDecoder().decode(EstateAdminPayload.self, from: data)
            } catch {
                logger.debug("ARIA_MCP admin/estates proxy unavailable: \(String(describing: error))")
            }
        }

        return EstatesPayload(estates: rollups, admin: ariaAdmin)
    }
}
