// TimingDerivation.swift
//
// ONE derivation from audit markers to the INGEST and CYCLE timing metrics,
// with two consumers: the benchmark harness (via the `moot_timing_report` MCP
// tool) and the daily performance-health duty. `deriveTimings` (DeriveTimings.swift)
// is the single source, so the two consumers cannot disagree.
//
// Inputs are the audit markers:
//   capture           — per-row start (the write landing)
//   encodeComplete    — per drain unit, anchored on the unit's first drawer,
//                       reason "session=<id> rows=<n>"
//   dreamStart/dreamEnd — estate-anchored cycle brackets
//   reindexComplete   — estate-anchored basis-retrain completion, the
//                       CYCLE tier-3 boundary
//
// Outputs: INGEST samples and bulk-throughput samples, and the four
// CYCLE tiers per captured row:
//   tier 1 lexical    — 0 by construction (the row lands at capture)
//   tier 2 vector     — encode completion for the row's unit (== INGEST)
//   tier 3 novel-term — first reindexComplete AFTER the capture (nil when no
//                       retrain has happened yet: the tier is UNBOUNDED, which
//                       is the state of an estate with no retrain cadence)
//   tier 4 dreamt     — first dreamEnd AFTER the capture
//
// READ and WRITE times stay client-side stopwatches: HLC physical time
// is millisecond-grained, reads need finer, and the write ack is a client
// observation by definition.
//
// WATERMARK: the audit log is append-only and grows
// forever; a daily full scan is O(corpus) on exactly the estates the duty
// exists to protect. Callers page events via the audit log's
// `iterate(after:…)` and feed them here with the previous watermark; the
// returned watermark is the HLC physical time of the last event consumed.
// Pure and deterministic: no clock, no I/O.

import Foundation

/// The derived timing samples for one scan window.
public struct TimingDerivation: Sendable {
    /// Exact per-row INGEST milliseconds: encode-complete marker time minus
    /// the anchor row's capture time, ONLY for single-row drain units
    /// (rows=1 — a production single write is its own unit, so the marker is
    /// exact). Sorted ascending for stable percentiles.
    public let ingestExactMs: [Int64]
    /// Bulk-unit throughput samples: (rows, wallMs) per drain unit with
    /// rows > 1 — one marker per unit instead of N.
    public let ingestBulk: [(rows: Int, wallMs: Int64)]
    /// CYCLE tier-2 (vector within existing vocabulary) per anchored row, ms.
    /// Identical inputs to ingestExactMs by construction; kept as its own
    /// field so a report can name the tier without re-deriving.
    public let cycleVectorMs: [Int64]
    /// CYCLE tier-3 (row's own novel terms) per captured row, ms — nil-free:
    /// rows with NO subsequent retrain are counted in `cycleNovelUnbounded`
    /// instead, because averaging in an open-ended wait would flatter nobody
    /// and dropping it silently would hide the gap.
    public let cycleNovelMs: [Int64]
    /// Captured rows the window saw with no reindexComplete after them —
    /// tier 3 unbounded. Nonzero on any estate with no retrain cadence.
    public let cycleNovelUnbounded: Int
    /// CYCLE tier-4 (dreamt) per captured row, ms; rows with no subsequent
    /// dreamEnd are counted in `cycleDreamtUnbounded`.
    public let cycleDreamtMs: [Int64]
    public let cycleDreamtUnbounded: Int
    /// HLC physical time of the last event consumed — the caller persists
    /// this and passes it as `sinceExclusiveMs` next scan.
    public let watermarkMs: Int64
}
