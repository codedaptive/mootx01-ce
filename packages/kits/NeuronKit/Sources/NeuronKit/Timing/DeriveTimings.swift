// DeriveTimings.swift
//
// The derivation from audit markers to `TimingDerivation` (TimingDerivation.swift), with its two parsing helpers.

import Foundation

/// Derives INGEST and CYCLE samples from one window of audit events.
///
/// `events` must be the full window in HLC order (the audit log's `iterate`
/// returns HLC-ascending); `sinceExclusiveMs` is the previous watermark and
/// only bounds the CAPTURES measured — marker events earlier in the window
/// never pair with captures at or before the watermark, so a row is measured
/// exactly once across successive scans.
///
/// Boundary semantics are deliberate and simple: tier boundaries pair a
/// capture with the FIRST qualifying marker strictly after it. A marker in
/// the same millisecond as the capture pairs (delta 0) — sub-millisecond
/// encode is real on an in-memory estate.
public func deriveTimings(
    events: [TimingAuditEvent],
    sinceExclusiveMs: Int64
) -> TimingDerivation {
    var captures: [(rowID: UUID, t: Int64)] = []
    var encodeMarkers: [(anchor: UUID, t: Int64, rows: Int)] = []
    var reindexTimes: [Int64] = []
    var dreamEndTimes: [Int64] = []
    var watermark = sinceExclusiveMs

    for e in events {
        watermark = max(watermark, e.physicalTimeMs)
        switch e.verb {
        case "capture":
            if e.physicalTimeMs > sinceExclusiveMs {
                captures.append((e.rowID, e.physicalTimeMs))
            }
        case "encodeComplete":
            let rows = markerRows(e.reason) ?? 1
            encodeMarkers.append((e.rowID, e.physicalTimeMs, rows))
        case "reindexComplete":
            reindexTimes.append(e.physicalTimeMs)
        case "dreamEnd":
            dreamEndTimes.append(e.physicalTimeMs)
        default:
            continue
        }
    }

    var captureByRow: [UUID: Int64] = [:]
    for c in captures { captureByRow[c.rowID] = captureByRow[c.rowID] ?? c.t }

    var ingestExact: [Int64] = []
    var bulk: [(rows: Int, wallMs: Int64)] = []
    for m in encodeMarkers {
        guard let t0 = captureByRow[m.anchor], m.t >= t0 else { continue }
        if m.rows == 1 {
            ingestExact.append(m.t - t0)
        } else {
            bulk.append((rows: m.rows, wallMs: m.t - t0))
        }
    }
    ingestExact.sort()

    // Tier 3/4: first qualifying estate-level marker strictly-or-equal after
    // each capture. Marker lists are small (one per retrain / dream cycle);
    // a linear scan per capture over sorted lists stays cheap.
    reindexTimes.sort()
    dreamEndTimes.sort()
    var novel: [Int64] = []
    var novelUnbounded = 0
    var dreamt: [Int64] = []
    var dreamtUnbounded = 0
    for c in captures {
        if let t = firstAtOrAfter(c.t, in: reindexTimes) {
            novel.append(t - c.t)
        } else {
            novelUnbounded += 1
        }
        if let t = firstAtOrAfter(c.t, in: dreamEndTimes) {
            dreamt.append(t - c.t)
        } else {
            dreamtUnbounded += 1
        }
    }
    novel.sort()
    dreamt.sort()

    return TimingDerivation(
        ingestExactMs: ingestExact,
        ingestBulk: bulk,
        cycleVectorMs: ingestExact,
        cycleNovelMs: novel,
        cycleNovelUnbounded: novelUnbounded,
        cycleDreamtMs: dreamt,
        cycleDreamtUnbounded: dreamtUnbounded,
        watermarkMs: watermark
    )
}

/// Parses `rows=<n>` out of a marker reason ("session=<id> rows=<n>").
/// nil when the reason is absent or carries no rows field.
func markerRows(_ reason: String?) -> Int? {
    guard let reason else { return nil }
    for token in reason.split(separator: " ") where token.hasPrefix("rows=") {
        return Int(token.dropFirst("rows=".count))
    }
    return nil
}

/// First element >= t in an ascending-sorted array (binary search).
func firstAtOrAfter(_ t: Int64, in sorted: [Int64]) -> Int64? {
    var lo = 0, hi = sorted.count
    while lo < hi {
        let mid = (lo + hi) / 2
        if sorted[mid] < t { lo = mid + 1 } else { hi = mid }
    }
    return lo < sorted.count ? sorted[lo] : nil
}
