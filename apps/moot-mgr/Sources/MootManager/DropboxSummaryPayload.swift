// DropboxSummaryPayload.swift
//
// Codable payload for the moot-mgr loopback HTTP read-API (MOOT_MGR_SPEC §13, Routes).
// Metadata only: no rung/memory content is projected onto a read payload.

import Foundation

// MARK: - DropboxSummaryPayload (nested in ServerPayload)

/// Per-dropbox activity summary for the Connects tab and Overview observer panel.
///
/// Summarises how many metric samples and events each observer dropbox has emitted
/// into the stats store, plus the ISO-8601 timestamp of the most-recent sample.
/// Dropbox name is the `dropboxID` string the emitting consumer registers with the
/// `PersistenceStatsSink` (e.g. "aria_mcp.server", "substrate.kernel").
public struct DropboxSummaryPayload: Codable, Sendable, Equatable {
    /// The observer dropbox identifier (emitter-registered string).
    public let name: String
    /// Number of metric samples from this dropbox currently in the store.
    public let metricCount: Int
    /// Number of event samples from this dropbox currently in the store.
    public let eventCount: Int
    /// ISO-8601 UTC timestamp of the most-recent sample (metric or event) from
    /// this dropbox, or nil when no samples have been received (impossible in
    /// practice — a dropbox only appears here after emitting).
    public let lastSeenISO: String?

    public init(name: String, metricCount: Int, eventCount: Int, lastSeenISO: String?) {
        self.name = name
        self.metricCount = metricCount
        self.eventCount = eventCount
        self.lastSeenISO = lastSeenISO
    }
}
