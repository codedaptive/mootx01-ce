// StatusReport+Render.swift
//
// The plain-text rendering of a StatusReport for the CLI `status` subcommand.

import Foundation
import ObserverSink
import PersistenceKit

// MARK: - Plain-text rendering

extension StatusReport {

    /// Render the report as a plain-text block for the CLI `status` subcommand.
    ///
    /// Deterministic: groups are pre-sorted by key, so the same store state
    /// renders identically. Timestamps use ISO-8601 UTC for stable output.
    ///
    /// - Returns: A multi-line human-readable summary.
    public func renderText() -> String {
        var lines: [String] = []
        lines.append("moot-mgr status")
        lines.append("  monitoring: \(monitoringEnabled ? "ON" : "OFF")")
        lines.append("  totals: \(totalMetrics) metrics, \(totalEvents) events")

        lines.append("  by dropbox:")
        if byDropbox.isEmpty {
            lines.append("    (none)")
        } else {
            for g in byDropbox {
                lines.append("    \(g.key): \(g.metricCount) metrics, \(g.eventCount) events")
            }
        }

        lines.append("  by estate:")
        if byEstate.isEmpty {
            lines.append("    (none)")
        } else {
            for g in byEstate {
                lines.append("    \(g.key): \(g.eventCount) events")
            }
        }

        lines.append("  recent events:")
        if recentEvents.isEmpty {
            lines.append("    (none)")
        } else {
            for ev in recentEvents {
                let ts = MootManager.iso8601String(from: ev.ts)
                lines.append("    [\(ts)] \(ev.kind) noun=\(ev.nounType) estate=\(ev.estate) dropbox=\(ev.dropboxID)")
            }
        }

        lines.append("  store health:")
        if let h = storeHealth {
            lines.append("    size: \(h.logicalSizeBytes) bytes")
            if let pages = h.pageCount { lines.append("    pages: \(pages)") }
            if let free = h.freelistPageCount { lines.append("    freelist pages: \(free)") }
            if let wal = h.walFrameCount { lines.append("    WAL frames: \(wal)") }
            if let hit = h.cacheHitRatio { lines.append("    cache hit ratio: \(hit)") }
        } else {
            lines.append("    (introspection unavailable)")
        }

        return lines.joined(separator: "\n")
    }
}
