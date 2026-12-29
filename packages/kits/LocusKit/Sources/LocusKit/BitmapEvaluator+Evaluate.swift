import Foundation
import SubstrateML
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

extension BitmapEvaluator {
    // MARK: - Public entry point

    /// Evaluate `frame` against `drawers`.
    ///
    /// `drawers` is the pre-pruned, non-tombstoned candidate set. The
    /// caller (`Estate.liveRows`) runs fingerprint pruning (§ 7.9.4 step 1,
    /// `containerSurvives`) BEFORE this call and hands in the surviving
    /// rows — not the full corpus. The evaluator still re-checks tombstone
    /// exclusion at the bitmap tier in case the caller's pre-filter ever
    /// loosens.
    ///
    /// - Parameters:
    ///   - frame: the caller's recall frame.
    ///   - drawers: all drawers under consideration.
    ///   - store: the backing substrate; used for `auditEventsForRow`
    ///     lookups during historical reconstruction via
    ///     `AuditLogFold.projectStateAt`, and body reads for event-time ties.
    /// - Returns: the ordered, filtered slice of drawers ready for
    ///   `RecallStream` to page out, with their held content unchanged.
    /// - Throws: Propagates substrate errors during historical reconstruction
    ///   and event-time tie body reads.
    public static func evaluate(
        frame: RecallFrame,
        drawers: [Drawer],
        store: DrawerStore,
        nodeNames: [String: (wing: String, room: String)] = [:]
    ) async throws -> [Drawer] {
        try await evaluate(
            chain: insertDefaults(frame.filterChain),
            frame: frame,
            drawers: drawers,
            store: store,
            nodeNames: nodeNames
        )
    }

    /// Evaluates `frame` and reports rows withheld only by the implicit
    /// sensitivity ceiling.
    ///
    /// The count is derived by evaluating the same loaded candidates with all
    /// non-sensitivity defaults intact and the implicit ceiling omitted. Rows
    /// withheld by another predicate never contribute to this value.
    public static func evaluateResult(
        frame: RecallFrame,
        drawers: [Drawer],
        store: DrawerStore,
        nodeNames: [String: (wing: String, room: String)] = [:]
    ) async throws -> BitmapEvaluationResult {
        let chain = insertDefaults(frame.filterChain)
        let rows = try await evaluate(
            chain: chain, frame: frame, drawers: drawers, store: store, nodeNames: nodeNames
        )

        guard !frame.filterChain.contains(where: isBitmapSensitivityFilter) else {
            return BitmapEvaluationResult(rows: rows, withheldBySensitivity: 0)
        }

        let rowsWithoutDefaultCeiling = try await evaluate(
            chain: insertDefaults(frame.filterChain, includeSensitivityDefault: false),
            frame: frame,
            drawers: drawers,
            store: store,
            nodeNames: nodeNames,
            ordered: false
        )
        return BitmapEvaluationResult(
            rows: rows,
            withheldBySensitivity: rowsWithoutDefaultCeiling.count - rows.count
        )
    }

    /// Counts the rows admitted by the defaulted chain without reading sort bodies.
    static func admittedCount(
        frame: RecallFrame,
        drawers: [Drawer],
        store: DrawerStore,
        nodeNames: [String: (wing: String, room: String)] = [:]
    ) async throws -> Int {
        try await evaluate(
            chain: insertDefaults(frame.filterChain),
            frame: frame,
            drawers: drawers,
            store: store,
            nodeNames: nodeNames,
            ordered: false
        ).count
    }
}
