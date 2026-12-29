// Over 150 lines: rebuildTemporal(from:startWatermark:eventTimes:decayNowMs:) is one function; splitting its body would be a logic change.
// MatrixTier+rebuildTemporal.swift
//
// The T rebuild from the audit log. The matrix tier and its
// coordinate model are described in MatrixTier.swift.

import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated implementations of every
// primitive listed in docs/engineering/HARNESS_REFERENCE.md. If you
// need SimHash, Hamming, OR-reduce, Fingerprint256 ops, HammingNN
// top-K, HLC, AuditGate, MatrixDecay, AuditLogFold, Bradley-Terry,
// NMF, FFT, eigenvalue centrality, or any other substrate primitive,
// it's already in SubstrateTypes / SubstrateKernel / SubstrateML.
// Specs: SUBSTRATETYPES_SPEC, SUBSTRATEKERNEL_SPEC and SUBSTRATEML_SPEC.
// Drift is caught by `make harness-validate-vectors`.
// ─────────────────────────────────────────────────────────────────
import SubstrateTypes
// SubstrateML is imported here to access TemporalCausalityFold,
// the canonical T-matrix engine (cookbook §6.4). Importing SubstrateML
// (algorithms) does not invert the kit layering graph.
import SubstrateML

extension MatrixTier {
    // MARK: - rebuildTemporal

    /// Rebuild the T (temporal causality) matrix from the unified audit log.
    ///
    /// This is SEPARATE from `rebuild(from:)`, which populates F, C, and O.
    /// Calling `rebuild(from:)` alone does NOT populate T — temporal causality
    /// crosses *pairs* of rows captured at different times, whereas F/O derive
    /// from individual rows. Use `fullRebuild(from:eventTimes:)` to populate
    /// F, O, C, and T together.
    ///
    /// Implementation:
    ///   1. Converts UnifiedAuditEntry → TemporalAuditEntry at this kit
    ///      boundary (SubstrateML cannot import GeniusLocusKit).
    ///   2. Calls `TemporalCausalityFold.fold` from `startWatermark`. The
    ///      default `.zero` replays the full log.
    ///   3. Applies each delta via `applyTemporalEvent`.
    ///   4. Sets `temporalWatermarkHLC` to the fold's returned watermark.
    ///
    /// The rebuild is idempotent on the same log: replaying the same log
    /// twice from a fresh MatrixTier produces a cell-equal result because
    /// T counts pairs and the fold is deterministic.
    public static func rebuildTemporal(
        from log: UnifiedAuditLog,
        startWatermark: HLC = .zero,
        eventTimes: [UUID: Int64] = [:],
        decayNowMs: Int64? = nil
    ) -> MatrixTier {
        var tier = MatrixTier()

        // Temporal causality keys off the authored event time (`eventTime`),
        // never the capture HLC. A bulk historical import stamps every drawer
        // with one capture HLC (same physicalTime), so HLC-based lags are all 0
        // and no pairs form. The real causal structure lives in each drawer's
        // eventTime. We substitute eventTime (ms) into the entry's physicalTime,
        // keeping the real HLC's logicalCount and nodeID so the fold's tie-break
        // stays deterministic. The fold requires ascending input, so entries are
        // then re-sorted into eventTime order. When `eventTimes` has no entry for
        // a row (streaming capture, where eventTime == captureTime), the real HLC
        // is used, so the substituted clock equals the original.
        func temporalClock(for entry: UnifiedAuditEntry) -> HLC {
            guard let evMs = eventTimes[entry.rowID] else { return entry.hlc }
            return HLC(physicalTime: evMs,
                       logicalCount: entry.hlc.logicalCount,
                       nodeID: entry.hlc.nodeID)
        }

        // Incremental prune: drop entries that cannot pair with any post-watermark
        // entry inside the fold window. The fold keeps an earlier entry S as a
        // source for a later entry T whenever
        //   floor((T.clock − S.clock) / 60_000) <= windowMinutes
        // i.e. the clock delta is at most windowMinutes*60_000 + 59_999 ms
        // (the last ms before the integer division exceeds the window).
        // Therefore S can legitimately be as early as
        //   watermark.physicalTime − windowMinutes*60_000 − 59_999
        // which equals watermark − ((windowMinutes+1)*60_000 − 1). The cutoff must
        // use the full span: a shorter one drops sources the fold keeps and breaks
        // the incremental == full-rebuild invariant.
        //
        // A full rebuild (startWatermark == .zero) keeps every entry
        // (cutoff Int64.min) so the O(N) buffer scan covers the whole log.
        let temporalCutoffMs: Int64 = startWatermark == .zero
            ? Int64.min
            : startWatermark.physicalTime - ((Int64(Self.temporalWindowMinutes) + 1) * 60_000 - 1)
        // Build (originalIndex, clock, coords). The index is a deterministic
        // secondary sort key, so rows with an identical substituted clock
        // (same eventTime, logical count, and node) order the same way on every run.
        let built: [(idx: Int, clock: HLC, coords: [TemporalFieldCoord])] =
            log.orderedEntries.enumerated().compactMap { (idx, entry) in
                guard entry.verb == .capture || entry.verb == .expunge else { return nil }
                // Exclude the wikidataQID coordinate from T. QID is the
                // high-cardinality per-content concept the FDC classifier
                // resolved. It is meaningful for co-occurrence (O, within-event
                // structure), but as a temporal (T, cross-event) coordinate it
                // pairs every distinct concept with every other, generating a
                // unique source×target key per content pair. That is noise rather
                // than causal signal, and the dominant term in the T key blow-up on
                // a dense import window. It stays in O (rebuild()); it is dropped
                // here only. See the 512-source temporal-matrix bound.
                guard entry.fieldPath != "wikidataQID" else { return nil }
                let clock = temporalClock(for: entry)
                guard clock.physicalTime >= temporalCutoffMs else { return nil }
                let coords: [TemporalFieldCoord]
                switch entry.afterValue {
                case .bitmap(let v):
                    coords = [TemporalFieldCoord(
                        fieldPath: entry.fieldPath,
                        valueRepr: "bitmap:\(v)")]
                case .string(let s):
                    coords = [TemporalFieldCoord(
                        fieldPath: entry.fieldPath,
                        valueRepr: "string:\(s)")]
                case .integer(let v):
                    coords = [TemporalFieldCoord(
                        fieldPath: entry.fieldPath,
                        valueRepr: "integer:\(v)")]
                case .bytes(let b):
                    coords = [TemporalFieldCoord(
                        fieldPath: entry.fieldPath,
                        valueRepr: "bytes:\(b.count)")]
                case .null:
                    // Null after-value contributes no coordinate; the entry
                    // advances the watermark but generates no T pairs.
                    coords = []
                }
                return (idx, clock, coords)
            }
        let temporalEntries: [TemporalAuditEntry] = built
            .sorted { a, b in a.clock != b.clock ? a.clock < b.clock : a.idx < b.idx }
            .map { TemporalAuditEntry(hlc: $0.clock, fieldCoords: $0.coords) }

        // Full rebuild passes `.zero` (process every entry as "new"). Incremental
        // hydration passes the persisted `temporalWatermarkHLC` so the fold emits
        // only the new cross-pairs, including window-boundary pairs against
        // pre-watermark entries. Those merge additively onto the loaded T.
        let foldResult = TemporalCausalityFold.fold(
            entries: temporalEntries,
            windowMinutes: Self.temporalWindowMinutes,
            startWatermark: startWatermark,
            decayNowMs: decayNowMs)

        for (foldKey, delta) in foldResult.deltas {
            // applyTemporalEvent re-derives the bucket via Self.lagBucket, so the
            // bucket value is passed as deltaMinutes and maps back to that bucket.
            let src = MatrixValueCoord(
                fieldPath: foldKey.source.fieldPath,
                value: decodeValueRepr(foldKey.source.valueRepr))
            let tgt = MatrixValueCoord(
                fieldPath: foldKey.target.fieldPath,
                value: decodeValueRepr(foldKey.target.valueRepr))
            tier.applyTemporalEvent(
                source: src,
                target: tgt,
                deltaMinutes: foldKey.lagBucket,
                delta: delta)
        }

        tier.temporalWatermarkHLC = foldResult.newWatermark
        if let decayNowMs {
            for (foldKey, weight) in foldResult.weightedDeltas {
                let key = MatrixTemporalKey(
                    source: MatrixValueCoord(
                        fieldPath: foldKey.source.fieldPath,
                        value: decodeValueRepr(foldKey.source.valueRepr)),
                    target: MatrixValueCoord(
                        fieldPath: foldKey.target.fieldPath,
                        value: decodeValueRepr(foldKey.target.valueRepr)),
                    lagBucket: foldKey.lagBucket)
                tier.temporalCausalityDecayed[key] = weight
            }
            tier.decayedAsOfMs = decayNowMs
        }
        return tier
    }
}
