// GraphAnalyticPayload.swift
//
// Codable payload for the moot-mgr loopback HTTP read-API (MOOT_MGR_SPEC §13, Routes).
// Metadata only: no rung/memory content is projected onto a read payload.

import Foundation

/// One VizGraph analytic-signal summary row: the latest value the resident host
/// read from the stats store for a (estate, signal) pair, plus its freshness.
///
/// Served from the local stats store, so they do not depend on a structure
/// snapshot: each signal is an aggregate metric tagged by estate.
public struct GraphAnalyticPayload: Codable, Sendable, Equatable {
    /// The estate the signal was emitted for.
    public let estate: String
    /// Canonical signal name (`VizGraphSignals.*`): "community.assignment",
    /// "centrality.score", "nmf.factor", "anomaly.flag", "edge.decayed_weight".
    public let signal: String
    /// The latest sample value (semantics per VizGraphSignals.swift — e.g.
    /// community count, completion indicator, reconstruction error, z-score,
    /// decay factor).
    public let value: Double
    /// ISO-8601 UTC timestamp of the latest sample for this (estate, signal).
    public let ts: String
    /// Number of samples retained for this (estate, signal) — a freshness/volume
    /// hint for the overlay.
    public let sampleCount: Int

    public init(estate: String, signal: String, value: Double, ts: String, sampleCount: Int) {
        self.estate = estate
        self.signal = signal
        self.value = value
        self.ts = ts
        self.sampleCount = sampleCount
    }
}
