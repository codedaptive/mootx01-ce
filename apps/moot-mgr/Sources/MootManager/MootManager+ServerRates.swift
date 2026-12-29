// MootManager+ServerRates.swift
//
// The RPC rate and CPU percentage derived from the two most-recent server samples.

import Foundation
import ObserverSink

extension MootManager {
    /// Derive the RPC rate and CPU percentage from the newest two samples of
    /// `server.rpc_count` and `server.cpu_user_ms`.
    ///
    /// - Parameter latestByName: `[name: (newer, older)]` as `latestServerMetrics(store:)` returns it.
    /// - Returns: `rpcRate` in RPCs per second and `cpuPct` in 0...100; each is nil
    ///   when its metric has fewer than two samples or no wall time between them.
    static func serverRates(
        _ latestByName: [String: (MetricRow, MetricRow?)]
    ) -> (rpcRate: Double?, cpuPct: Double?) {
        // --- Delta-derived rates ---
        // rpcRate: delta RPC count / wall seconds between the two most-recent samples.
        // Nil when fewer than two samples exist (cold start, monitoring just enabled).
        let rpcRate: Double? = {
            guard let (newer, older) = latestByName["server.rpc_count"],
                  let olderRow = older else { return nil }
            let wallSeconds = newer.ts.timeIntervalSince(olderRow.ts)
            guard wallSeconds > 0 else { return nil }
            return max(0, newer.value - olderRow.value) / wallSeconds
        }()

        // cpuPct: (delta cpu_user_ms / wall_ms) * 100. Approximates the user-mode
        // CPU fraction consumed by this process between the two most-recent samples.
        let cpuPct: Double? = {
            guard let (newer, older) = latestByName["server.cpu_user_ms"],
                  let olderRow = older else { return nil }
            let wallMs = newer.ts.timeIntervalSince(olderRow.ts) * 1000.0
            guard wallMs > 0 else { return nil }
            return min(100.0, max(0, (newer.value - olderRow.value) / wallMs * 100.0))
        }()

        return (rpcRate: rpcRate, cpuPct: cpuPct)
    }
}
