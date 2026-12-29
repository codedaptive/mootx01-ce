// TemporalCausalityFold.swift
//
// Temporal causality fold — cookbook §6.4 algorithm implementation.
//
// This engine processes a sorted slice of audit entries and produces
// delta cells for the T (temporal causality) matrix. The fold is
// pure, deterministic, and off-hot-path: it is invoked by the hourly
// T-population signal (TemporalCausalitySignal in GeniusLocusKit),
// not on the capture hot path.
//
// Design note — local types vs. GeniusLocusKit types:
//
//   TemporalCausalityFold lives in SubstrateML, which cannot import
//   GeniusLocusKit (that would invert the dependency graph).
//   GeniusLocusKit types such as UnifiedAuditEntry, MatrixTemporalKey,
//   and MatrixValueCoord are therefore not directly usable here.
//
//   The fold operates on `TemporalAuditEntry` (a GeniusLocusKit-neutral
//   struct) and returns `TemporalCausalityKey` results. The caller at
//   the GeniusLocusKit boundary converts UnifiedAuditEntry→TemporalAuditEntry
//   on input and TemporalCausalityKey→MatrixTemporalKey on output.
//
//   This is the standard layering bridge: the algorithm is pure and
//   substrate-type-independent; the composition kit owns the mapping.
//
// Algorithm (cookbook §6.4):
//
//   For each new entry E (HLC > startWatermark):
//     evict from buffer entries where minuteDiff(E, older) > windowMinutes
//     for each older entry O in buffer:
//       deltaMinutes = minuteDiff(E.hlc, O.hlc)
//       bucket = lagBucket(forMinutes: deltaMinutes)
//       for each srcCoord in O.fieldCoords:
//         for each tgtCoord in E.fieldCoords:
//           emit delta[(srcCoord, tgtCoord, bucket)] += 1
//     add E to buffer
//     advance newWatermark to E.hlc
//
// Determinism: same sorted input → same delta sequence in same order.
// No clocks, no randomness.
//
// Cookbook references:
//   §6.4   Temporal causality matrix T definition, update rule
//   §6.8   Lazy multiplicative decay (applied by caller, not here)
//
// The fold has no cadence of its own. The GeniusLocusKit caller,
// TemporalCausalitySignal, runs it on its `defaultCadenceSeconds` (3600 s,
// hourly by default; packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Brain/Signals/TemporalCausalitySignal.swift).
// The default is a value on that signal, not a guarantee of this fold.

import Foundation
import SubstrateTypes

// MARK: - The fold

/// Pure engine for the T-matrix temporal causality population pass.
///
/// Each call to `fold(entries:windowMinutes:startWatermark:)` processes
/// entries whose HLC > startWatermark, pairs them with earlier entries
/// within the window, and returns per-key count deltas to add to T.
///
/// The caller (GeniusLocusKit's `MatrixTier.rebuildTemporal`) is
/// responsible for:
/// - Pre-sorting entries ascending by HLC (required for determinism).
/// - Converting UnifiedAuditEntry → TemporalAuditEntry before the call.
/// - Converting TemporalCausalityKey → MatrixTemporalKey after the call.
/// - Writing the returned deltas into MatrixTier via applyTemporalEvent.
public enum TemporalCausalityFold {

    /// Log-spaced lag bucket boundaries in minutes (cookbook §6.4).
    /// Must mirror `MatrixTier.lagBuckets` exactly.
    public static let lagBuckets: [Int] = [1, 2, 4, 8, 16, 32, 64, 128]

    /// Window cap for T — pairs whose capture-time delta exceeds
    /// `windowMinutes` are excluded (cookbook §6.4: 256 minutes).
    public static let defaultWindowMinutes: Int = 256

    /// Occupancy cap for the pairing buffer (cookbook §6.4). A new entry pairs against at most the `maxWindowOccupancy`
    /// most-recent in-window sources; older in-window entries are dropped as
    /// sources. This bounds the fold to O(entries × maxWindowOccupancy),
    /// converting the otherwise-quadratic cost on a degenerate window (e.g. a
    /// bulk historical import where tens of thousands of events fall inside one
    /// 256-minute window) into a linear pass. The dropped sources are the
    /// oldest in the window — the weakest temporal proximity — so the near-lag
    /// causal signal the T matrix exists to capture is preserved. The value
    /// is pinned by the conformance vectors.
    public static let maxWindowOccupancy: Int = 512
}
