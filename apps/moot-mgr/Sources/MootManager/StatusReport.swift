// StatusReport.swift
//
// The read/status surface data model for moot-mgr: the structured summary the
// CLI `status` subcommand prints.
//
// Granularity: the summary groups samples BY DROPBOX and BY ESTATE rather than
// collapsing to a single global figure. Headline counts (totals) are kept too,
// but the per-group breakdowns are the primary view.

import Foundation
import ObserverSink
import PersistenceKit

// MARK: - StatusReport

/// A point-in-time summary of the manager's stats store.
///
/// Built by `MootManager.status(now:recentEventLimit:)`. Carries the global
/// monitoring flag, headline totals, per-dropbox and per-estate breakdowns,
/// the most-recent events, and the store's own DB-layer health.
///
/// Not `Equatable`: `EventRow` (from ObserverSink) is not `Equatable`, so the
/// report as a whole has no value-equality. Tests assert on individual fields.
public struct StatusReport: Sendable {

    /// Whether monitoring is currently enabled (the global on/off switch).
    public let monitoringEnabled: Bool

    /// Total metric samples in the store across all dropboxes.
    public let totalMetrics: Int

    /// Total event samples in the store across all dropboxes.
    public let totalEvents: Int

    /// Per-dropbox sample breakdown, sorted by key for stable output.
    public let byDropbox: [GroupCount]

    /// Per-estate event breakdown, sorted by key for stable output.
    /// Estate attribution comes from event rows only (`estate` is an event-level
    /// field). Metric rows also carry an `estate` tag, but this breakdown does not
    /// count them.
    public let byEstate: [GroupCount]

    /// The most-recent events (newest first), up to the caller's limit.
    public let recentEvents: [EventRow]

    /// DB-layer health of the manager's own stats store, or `nil` if the
    /// backend does not support introspection.
    public let storeHealth: StorageStats?

    public init(
        monitoringEnabled: Bool,
        totalMetrics: Int,
        totalEvents: Int,
        byDropbox: [GroupCount],
        byEstate: [GroupCount],
        recentEvents: [EventRow],
        storeHealth: StorageStats?
    ) {
        self.monitoringEnabled = monitoringEnabled
        self.totalMetrics = totalMetrics
        self.totalEvents = totalEvents
        self.byDropbox = byDropbox
        self.byEstate = byEstate
        self.recentEvents = recentEvents
        self.storeHealth = storeHealth
    }
}
