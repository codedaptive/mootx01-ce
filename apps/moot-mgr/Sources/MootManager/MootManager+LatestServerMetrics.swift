// MootManager+LatestServerMetrics.swift
//
// The latest and second-latest sample of each named server metric, for `GET /api/server`.

import Foundation
import ObserverSink

extension MootManager {
    /// Read the server metric samples and keep, per metric name, the newest
    /// sample and the one before it.
    ///
    /// - Parameter store: The opened stats store.
    /// - Returns: `[name: (newer, older)]` for each of the six server metric names
    ///   that has a sample; `older` is nil until the second sample arrives.
    /// - Throws: `StorageError` from the store query.
    static func latestServerMetrics(store: StatsStore) async throws -> [String: (MetricRow, MetricRow?)] {
        // --- Server metric extraction (latest + second-latest per named metric) ---
        //
        // Bounded query: the name set is fixed and small (6 names). The targeted SQL
        // query keeps the server-metric surface to its intended names, so a noisy
        // producer cannot flood arbitrary metric names into the server section.
        // estatesPayload() and graphPayload() use the same named-set approach.
        let serverMetricNames: Set<String> = [
            "server.rss_mb", "server.cpu_user_ms", "server.rpc_count",
            "server.connections", "server.proto_version",
            "substrate.kernel.backend_selected",
        ]
        let serverMetrics = try await store.queryMetricsByNames(serverMetricNames)
        // latestByName[name] = (newer, older) — older is nil until the second sample arrives.
        var latestByName: [String: (MetricRow, MetricRow?)] = [:]
        for m in serverMetrics {
            if let (prev, _) = latestByName[m.name] {
                if m.ts > prev.ts {
                    // m is newer than current best — demote current best to the second slot
                    latestByName[m.name] = (m, prev)
                } else if latestByName[m.name]?.1 == nil || m.ts > latestByName[m.name]!.1!.ts {
                    // m is older than current best but newer than current second-best
                    latestByName[m.name] = (prev, m)
                }
            } else {
                latestByName[m.name] = (m, nil)
            }
        }
        return latestByName
    }
}
