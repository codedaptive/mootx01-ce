import Foundation
import GeniusLocusKit
import NeuronKit
import SubstrateML
import SubstrateTypes

/// Precedence — temporal causality antecedent recipe (Lens 3, Prediction).
///
/// Reads the estate's audit entries for a window via the GLK event-lag-pair
/// surface, folds them through `TemporalCausalityFold` into T-matrix deltas
/// (pure input shaping, not a reasoning step of its own), and surfaces the
/// Precedence lens to rank the strongest antecedents for a target field-value
/// coordinate. "What typically happens just before this field takes this value?"
///
/// Layer discipline (SPEC § 7 B-1/B-2): sequencing. GLK dormant reads
/// (`glkDrawerIDsForEventTimeWindow` + `glkEventLagPairs`), SubstrateML
/// `TemporalCausalityFold.fold` (input shaping, I-17), and NeuronKit
/// `precedence`. Read-only (B-6, I-6). No write verb. `now` is accepted but
/// not read by this recipe.
public enum Precedence {

    // Fold window in minutes: 128 matches the largest `MatrixTier.lagBuckets`
    // bucket. Pairs further apart than this cannot contribute to the T matrix.
    private static let foldWindowMinutes: Int = 128

    /// Read the estate's audit entries, fold them into T-matrix deltas, and
    /// rank antecedents for the target field-value coordinate.
    ///
    /// Empty entry set, k ≤ 0, or no entry targeting `target` yields an
    /// empty antecedent list (B-8 total-over-edge-input posture).
    ///
    /// Option A: only drawers whose `eventTime` falls within `window` contribute
    /// causal pairs. The causality fold (HLC ordering inside the audit log) is
    /// unchanged. Only which drawers participate is gated by eventTime. The
    /// allowed-ID set comes from `glkDrawerIDsForEventTimeWindow`, which uses
    /// `.structured` (no-blob) hydration, so no content is read. Drawers without
    /// an explicit eventTime fall back to `filedAt`, resolved at capture time,
    /// so the fallback is always non-nil.
    ///
    /// - Parameters:
    ///   - kit: Open GeniusLocusKit instance.
    ///   - handle: Open estate handle.
    ///   - window: Closed date range; only entries within this range are used.
    ///   - target: The field-value coordinate whose antecedents are sought.
    ///   - k: Maximum antecedents to return.
    ///   - now: Current clock tick for determinism (I-6).
    public static func run(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        window: ClosedRange<Date>,
        target: TemporalFieldCoord,
        k: Int,
        now: Date
    ) async throws -> PrecedenceOutput {
        try await run(reads: kit, handle: handle, window: window, target: target, k: k, now: now)
    }

    /// Gate temporal audit entries by drawer sensitivity and rank antecedents through the supplied reads.
    static func run(
        reads: some RecipeEstateReads,
        handle: EstateHandle,
        window: ClosedRange<Date>,
        target: TemporalFieldCoord,
        k: Int,
        now: Date
    ) async throws -> PrecedenceOutput {
        // Option A: pre-filter drawers by eventTime before gathering audit entries.
        // Drawer.id is a String; the audit log's UnifiedAuditEntry.rowID is a UUID.
        // allowedRowIDs holds lowercased UUID strings, matched in glkEventLagPairs
        // via entry.rowID.uuidString.lowercased().
        // Sensitivity ceiling: only drawers within the MCP disclosure
        // ceiling (normal/elevated) contribute. Restricted and secret drawers are
        // excluded, so their field-value coordinates are not emitted.
        let rawIDs = try await reads.glkDrawerIDsForEventTimeWindow(in: handle, window: window)
        // Structured hydration (no blob): only IDs and sensitivity bits are needed.
        let allDrawers = try await reads.allDrawers(
            in: handle, hydrationLevel: .structured, limit: nil)
        // Lowercase the sensitive IDs to match rawIDs, which are lowercased.
        // Without this, uppercase IDs (from UUID().uuidString) are never
        // subtracted, and restricted or secret drawers leak their coordinates.
        let sensitiveIDs = Set(
            allDrawers.filter { !$0.adjectiveSensitivity.isBulkExportable }
                .map { $0.id.lowercased() }
        )
        let allowedIDs = rawIDs.subtracting(sensitiveIDs)
        let entries = try await reads.glkEventLagPairs(
            in: handle, window: window, lagBuckets: MatrixTier.lagBuckets, allowedRowIDs: allowedIDs)
        let entryCount = entries.count

        // Fold from watermark .zero so every entry in the window is treated as
        // new and contributes causal pairs, as in the T-matrix cold start
        // (`MatrixTier.rebuildTemporal`).
        let foldResult = TemporalCausalityFold.fold(
            entries: entries,
            windowMinutes: foldWindowMinutes,
            startWatermark: .zero)

        let antecedents = NeuronKit.precedence(
            pairs: foldResult.deltas,
            target: target,
            k: k)

        return PrecedenceOutput(antecedents: antecedents, entryCount: entryCount)
    }
}
