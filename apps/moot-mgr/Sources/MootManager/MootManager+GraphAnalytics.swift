// MootManager+GraphAnalytics.swift
//
// The local analytic overlay of `GET /api/graph`: the VizGraph signal rows and
// the count-only community fallback, read from the ObserverSink stats store.

import Foundation
import ObserverSink

/// One (estate, signal) bucket of VizGraph samples.
fileprivate struct VizSampleKey: Hashable {
    let estate: String
    let signal: String
}

extension MootManager {
    /// Build the analytic overlay of the graph payload: one row per
    /// (estate, signal) with its latest sample, and the count-only community
    /// fallback from the `community.assignment` signal.
    ///
    /// - Parameters:
    ///   - store: The opened stats store.
    ///   - estate: Optional estate filter matched against each sample's estate tag.
    /// - Returns: The analytic rows sorted by (estate, signal), and the fallback communities.
    /// - Throws: `StorageError` from the event or metric queries.
    func graphAnalytics(store: StatsStore, estate: String?) async throws
        -> (analytics: [GraphAnalyticPayload], communities: [GraphCommunityPayload]) {
        let (latest, counts) = Self.latestVizSamples(try await Self.vizSignalMetrics(store: store), estate: estate)

        // Analytic overlay rows, sorted (estate, signal) for byte-stable output.
        let analytics = latest
            .sorted { $0.key.estate != $1.key.estate ? $0.key.estate < $1.key.estate : $0.key.signal < $1.key.signal }
            .map { key, row in
                GraphAnalyticPayload(
                    estate: key.estate,
                    signal: key.signal,
                    value: row.value,
                    ts: Self.iso8601String(from: row.ts),
                    sampleCount: counts[key] ?? 0
                )
            }
        return (analytics, Self.fallbackCommunities(latest))
    }

    /// Read the VizGraph signal samples of every dropbox the event stream names,
    /// bounded in dropbox count and in rows per dropbox.
    private static func vizSignalMetrics(store: StatsStore) async throws -> [MetricRow] {
        // The canonical VizGraph signal names (SubstrateML/VizGraphSignals.swift).
        // Kept inline (not imported from SubstrateML) so moot-mgr does not take a
        // dependency on the analytics layer just to recognise its metric names —
        // these strings are the wire contract between emitter and reader.
        let vizSignals: Set<String> = [
            "community.assignment", "centrality.score", "nmf.factor",
            "anomaly.flag", "edge.decayed_weight",
        ]

        // VizGraph signal metrics: filter by event dropboxIDs to prevent a full
        // metric_samples table scan when millions of unrelated rows are present.
        // Unlike queue metrics (one dropbox per estate), VizGraph signals from
        // SubstrateML may be emitted by a single dropboxID for multiple estates —
        // the estate is carried as a row tag, not encoded in the dropboxID.  So
        // queryMetricsByNames per dropboxID is used (not queryLatestMetricsByNames
        // AndDropboxes) to ensure rows for ALL estates within a dropboxID are
        // returned; latestVizSamples keeps the latest per (estate, signal).
        let vizEvents = try await store.queryEvents(dropboxID: nil)
        // DoS bound (unauthenticated loopback GET): the dropbox-ID cardinality
        // is attacker-influenceable (a poisoned local stats store can create
        // many unique dropbox IDs), and each drives a separate per-dropbox
        // query. Cap the fan-out; sorted for a deterministic selection.
        let vizDropboxIDs = Array(Set(vizEvents.map(\.dropboxID)).sorted().prefix(maxDropboxIDsPerQuery))
        var vizMetrics: [MetricRow] = []
        for dropboxID in vizDropboxIDs {
            // Bound the per-dropbox scan too: a single dropbox can retain many
            // historical viz rows. The dedup in latestVizSamples keeps
            // latest-per-key, so the newest `maxMetricRowsPerDropbox` rows are sufficient.
            let rows = try await store.queryMetricsByNames(
                vizSignals, dropboxID: dropboxID, limit: maxMetricRowsPerDropbox)
            vizMetrics.append(contentsOf: rows)
        }
        return vizMetrics
    }

    /// Group samples by (estate, signal), keeping the latest sample and the
    /// sample count of each group; samples outside the estate filter are skipped.
    private static func latestVizSamples(_ vizMetrics: [MetricRow], estate: String?)
        -> (latest: [VizSampleKey: MetricRow], counts: [VizSampleKey: Int]) {
        // Estate is a metric tag (VizGraphSignals); samples missing it are
        // bucketed under "unknown" rather than dropped.
        var latest: [VizSampleKey: MetricRow] = [:]
        var counts: [VizSampleKey: Int] = [:]
        for m in vizMetrics {
            // Honour the optional estate filter against the sample's estate tag.
            let est = m.tags["estate"] ?? "unknown"
            if let estate, !estate.isEmpty, estate != "all", est != estate { continue }
            let key = VizSampleKey(estate: est, signal: m.name)
            counts[key, default: 0] += 1
            if let prev = latest[key] {
                if m.ts > prev.ts { latest[key] = m }
            } else {
                latest[key] = m
            }
        }
        return (latest, counts)
    }

    /// Fallback community rollup from the `community.assignment` signal,
    /// whose value is the number of communities discovered for that estate
    /// (VizGraphSignals.swift). The signal carries only the count, so each
    /// entry is a count-only placeholder: nil label (no udcCode locally),
    /// size 0 (memberships unknown), id = running legend index. `graphPayload`
    /// replaces it with the snapshot's enriched descriptors only when the decoded
    /// snapshot carries a communities field.
    private static func fallbackCommunities(_ latest: [VizSampleKey: MetricRow]) -> [GraphCommunityPayload] {
        var communities: [GraphCommunityPayload] = []
        for (key, row) in latest.sorted(by: { $0.key.estate < $1.key.estate })
            where key.signal == "community.assignment" {
            // Clamp the untrusted metric value (NaN and ±inf included) to 0...10_000
            // before narrowing to Int, so a crafted sample can neither trap the
            // conversion nor trigger an unbounded allocation loop. 10,000 community
            // nodes is a generous ceiling; legitimate graph analytics never approach it.
            let communityCount = row.value.clampedInt(rounding: .toNearestOrAwayFromZero, in: 0...10_000)
            for _ in 0..<communityCount {
                communities.append(GraphCommunityPayload(
                    id: communities.count, code: nil, label: nil, size: 0
                ))
            }
        }
        return communities
    }
}
