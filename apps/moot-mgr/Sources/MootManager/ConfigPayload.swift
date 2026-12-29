// ConfigPayload.swift
//
// Codable payload for the moot-mgr loopback HTTP read-API (MOOT_MGR_SPEC §13, Routes).
// Metadata only: no rung/memory content is projected onto a read payload.

import Foundation

// MARK: - ConfigPayload (GET /api/config)

/// Current monitoring configuration (MOOT_MGR SPEC §13, /api/config).
///
/// The read-only projection of the control state the dashboard's Configuration
/// view renders: the monitoring flag, the retention window in seconds, and the
/// ISO-8601 cutoff the last retention pass used.
public struct ConfigPayload: Codable, Sendable, Equatable {
    /// Whether monitoring is currently enabled.
    public let monitoringEnabled: Bool
    /// The active retention window in whole seconds.
    public let retentionSeconds: Int
    /// ISO-8601 UTC timestamp the last retention pass rolled off data older than,
    /// or the epoch-zero sentinel ("1970-01-01T00:00:00.000Z") if none has run.
    public let retentionCutoff: String
    /// The topology view id the dashboard opens by default (`TopologyDefaultView`).
    public let topologyDefaultView: String

    public init(monitoringEnabled: Bool, retentionSeconds: Int, retentionCutoff: String,
                topologyDefaultView: String) {
        self.monitoringEnabled = monitoringEnabled
        self.retentionSeconds = retentionSeconds
        self.retentionCutoff = retentionCutoff
        self.topologyDefaultView = topologyDefaultView
    }
}
