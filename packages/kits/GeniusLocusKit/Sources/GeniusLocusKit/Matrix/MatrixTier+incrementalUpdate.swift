// MatrixTier+incrementalUpdate.swift
//
// The incremental fold of a loaded tier. The matrix tier and its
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
    /// Folds this (already-loaded snapshot) tier forward over `log`, applying only
    /// the entries past the persisted cursors. Hydration reads the matrix tier
    /// from its on-disk snapshot and never recomputes it from the whole audit log.
    ///
    /// F/O/C: replays capture/expunge/withdraw entries with `hlc > lastHLC`
    /// directly onto this tier via the shared `applyCaptureEntries` (a row's
    /// fields share one HLC, so the cursor splits cleanly on row boundaries, and
    /// a post-snapshot expunge of a pre-snapshot row lands its `-1` on the
    /// existing count). T: re-folds the full log from `temporalWatermarkHLC`, so
    /// only the new cross-pairs — including window-boundary pairs against
    /// pre-watermark entries — are emitted and merged additively via `addT`.
    ///
    /// Invariant (conformance-tested): for any split point, a snapshot
    /// `fullRebuild(prefix)` then `incrementalUpdate(fullLog)` equals
    /// `fullRebuild(fullLog)` cell-for-cell — including cross-cursor
    /// expunge/withdraw and temporal window-boundary pairs.
    public mutating func incrementalUpdate(
        from log: UnifiedAuditLog,
        eventTimes: [UUID: Int64] = [:]
    ) {
        let foCursor = lastHLC
        let newEntries = log.entriesInHLCOrder().filter { $0.hlc > foCursor }
        Self.applyCaptureEntries(into: &self, entries: newEntries)

        // T: fold from the persisted temporal watermark in eventTime space. A "new"
        // row (capture HLC > foCursor) can carry an eventTime before the persisted
        // temporalWatermarkHLC, which is common in bulk historical imports. The
        // incremental fold identifies new entries by their substituted clock >
        // temporalWatermarkHLC, so such a backdated row would be skipped as a
        // pre-watermark entry, emit no deltas, and diverge from a full rebuild.
        // If any new capture/expunge entry has a substituted temporal clock <=
        // temporalWatermarkHLC, the code runs a full temporal rebuild
        // (startWatermark = .zero) and replaces temporalCausality with the result.
        // Otherwise, where eventTime ≈ captureTime and entry ordering is monotonic
        // (streaming capture), the incremental fold is kept.
        let tWatermark = temporalWatermarkHLC
        let newCaptureRows = newEntries.filter {
            $0.verb == .capture || $0.verb == .expunge
        }
        let hasBackdated = newCaptureRows.contains { entry in
            let subClock: HLC
            if let evMs = eventTimes[entry.rowID] {
                subClock = HLC(physicalTime: evMs,
                               logicalCount: entry.hlc.logicalCount,
                               nodeID: entry.hlc.nodeID)
            } else {
                subClock = entry.hlc
            }
            return subClock <= tWatermark
        }
        let tStartWatermark: HLC = hasBackdated ? .zero : tWatermark
        let tDelta = MatrixTier.rebuildTemporal(
            from: log, startWatermark: tStartWatermark, eventTimes: eventTimes)
        if hasBackdated {
            // Full T rebuild: replace all existing T cells rather than merging,
            // because the rebuild result already encodes every cross-pair from
            // the complete log (including pairs the snapshot had accumulated).
            temporalCausality = tDelta.temporalCausality
        } else {
            for (key, count) in tDelta.temporalCausality {
                addT(key: key, delta: count)
            }
        }
        if tDelta.temporalWatermarkHLC > temporalWatermarkHLC {
            temporalWatermarkHLC = tDelta.temporalWatermarkHLC
        }
    }
}
