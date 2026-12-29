// TemporalCausalityFold+Fold.swift
//
// The fold pass of `TemporalCausalityFold` (TemporalCausalityFold.swift).

import Foundation
import SubstrateTypes

extension TemporalCausalityFold {
    /// Process a sorted entry sequence and return T-matrix deltas.
    ///
    /// - Parameters:
    ///   - entries: All entries visible to this fold pass, sorted
    ///     ascending by HLC. The caller MUST pre-sort; the fold does
    ///     not re-sort. Entries whose HLC ≤ startWatermark that fall
    ///     within the preceding windowMinutes boundary are included for
    ///     pair-matching as "earlier" entries; only entries with
    ///     HLC > startWatermark are treated as "new" and generate deltas.
    ///   - windowMinutes: Maximum lag in minutes for a pair to count.
    ///     Defaults to `defaultWindowMinutes` (256).
    ///   - startWatermark: Only entries with HLC > startWatermark are
    ///     "new" for this pass. Entries at or before the watermark that
    ///     are within windowMinutes of a new entry still serve as
    ///     sources for pair-matching.
    ///
    /// - Returns: A `FoldResult` containing:
    ///   - `deltas`: [(TemporalCausalityKey, Int64)] — aggregated
    ///     per-key deltas in stable emission order (source HLC ascending).
    ///     Caller adds each delta to the MatrixTier's T matrix.
    ///   - `newWatermark`: The HLC of the last new entry processed, or
    ///     `startWatermark` if no new entries were found.
    ///
    /// Determinism: same sorted input, same startWatermark, same
    /// windowMinutes → same deltas in the same order. No clocks or
    /// randomness inside this function.
    public static func fold(
        entries: [TemporalAuditEntry],
        windowMinutes: Int = defaultWindowMinutes,
        startWatermark: HLC,
        decayNowMs: Int64? = nil,
        decayHalfLifeSeconds: Double = DecayHalfLives.temporalCausalitySeconds
    ) -> FoldResult {
        // Rolling buffer of earlier entries whose HLC is within
        // windowMinutes of the current entry. Buffer is maintained in
        // ascending HLC order so the eviction check is a prefix scan.
        var buffer: [TemporalAuditEntry] = []

        // Accumulated delta map; keys are aggregated to avoid emitting
        // one tuple per pair occurrence. Stable ordering is recovered
        // after aggregation.
        var deltaMap: [TemporalCausalityKey: Int64] = [:]
        // Decayed projection accumulator (§6.8); populated only when a
        // decay clock is passed. Negative ages clamp to 0 (a future-stamped
        // pair is treated as "now" — the TypedDecayWeighting convention).
        var weightedMap: [TemporalCausalityKey: Double] = [:]

        // Stable ordering key for the delta map: records insertion
        // order for each key so that equal-HLC new entries produce a
        // deterministic output sequence.
        var keyOrder: [(TemporalCausalityKey, Int)] = []
        var keyIndex: [TemporalCausalityKey: Int] = [:]
        var ordinal = 0

        var newWatermark = startWatermark

        for entry in entries {
            // Evict entries from the buffer that are too old to pair
            // with this entry. The minute delta is computed from
            // physicalTime (milliseconds since epoch).
            buffer = buffer.filter { older in
                let deltaMs = entry.hlc.physicalTime - older.hlc.physicalTime
                let deltaMin = Int(deltaMs / 60_000)
                return deltaMin <= windowMinutes
            }

            if entry.hlc > startWatermark {
                // This is a "new" entry — generate deltas against buffer.
                if !entry.fieldCoords.isEmpty {
                    for older in buffer where !older.fieldCoords.isEmpty {
                        let deltaMs = entry.hlc.physicalTime - older.hlc.physicalTime
                        // deltaMs < 0 should never occur (entries are pre-sorted),
                        // but guard defensively. A 0-ms delta rounds to 0 minutes;
                        // the pair would map to bucket 1 (smallest boundary ≥ 0)
                        // which is correct — same-HLC entries are considered
                        // "within the 1-minute bucket."
                        let deltaMin = max(1, Int(deltaMs / 60_000))
                        let bucket = lagBucket(forMinutes: deltaMin)
                        for src in older.fieldCoords {
                            for tgt in entry.fieldCoords {
                                let key = TemporalCausalityKey(
                                    source: src,
                                    target: tgt,
                                    lagBucket: bucket)
                                if let idx = keyIndex[key] {
                                    // Key already seen; aggregate.
                                    keyOrder[idx] = (key, keyOrder[idx].1)
                                } else {
                                    // First occurrence; record insertion order.
                                    keyIndex[key] = ordinal
                                    keyOrder.append((key, ordinal))
                                    ordinal += 1
                                }
                                deltaMap[key, default: 0] += 1
                                if let decayNowMs {
                                    let ageSeconds = max(
                                        0, Double(decayNowMs - entry.hlc.physicalTime) / 1000.0)
                                    weightedMap[key, default: 0] += exp(
                                        -ageSeconds * Double.ln2 / decayHalfLifeSeconds)
                                }
                            }
                        }
                    }
                }
                // Advance the watermark to this entry's HLC.
                if entry.hlc > newWatermark {
                    newWatermark = entry.hlc
                }
            }

            // Add this entry to the buffer for future pair-matching,
            // regardless of whether it was "new". Entries at or before
            // the watermark serve as sources when later new entries arrive
            // within the window.
            buffer.append(entry)

            // Occupancy cap: retain only the maxWindowOccupancy most-recent
            // in-window entries as pairing sources. The buffer is ascending by
            // HLC, so the oldest sit at the front — drop them. This keeps the
            // per-entry eviction scan and pairing loop bounded regardless of how
            // many events share a window.
            if buffer.count > Self.maxWindowOccupancy {
                buffer.removeFirst(buffer.count - Self.maxWindowOccupancy)
            }
        }

        // Reconstruct deltas in stable insertion order.
        let orderedDeltas: [(TemporalCausalityKey, Int64)] = keyOrder
            .sorted { $0.1 < $1.1 }
            .compactMap { (key, _) in
                guard let count = deltaMap[key], count > 0 else { return nil }
                return (key, count)
            }

        return FoldResult(
            deltas: orderedDeltas, newWatermark: newWatermark,
            weightedDeltas: weightedMap)
    }
}
