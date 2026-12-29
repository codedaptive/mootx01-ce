import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import MootProductIdentity
import OSLog
import LocusKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {
    // MARK: - Empty-store column detection

    /// Name the scoring columns whose signal store is EMPTY for this recall
    /// (COL-1 automatic rule): such a column is excluded from the weighted
    /// score and its budget redistributed (`RecallSignalBudget`), instead of
    /// standing as a zero column that silently shifts weight onto the fixed
    /// agreement and pinned bonuses.
    ///
    /// Absence is read from the populated buffer AFTER `normalizeFinals`, so
    /// it needs no new protocol requirement on `GraphCache` / `PreferenceStore`:
    /// `normalizeFinals` leaves an all-zero column at 0.0 and lifts a non-zero
    /// uniform column to 0.5, so "every slot reads 0" is exactly "no
    /// measurement was taken".
    ///   - `.fieldFit` and `.matrix` are absent when no MatrixTier is
    ///     registered, or when the tier produced no measurement for any
    ///     candidate (no matrix rows behind the query coords).
    ///   - `.graph` is absent when no cache is registered or no candidate has a
    ///     graph score (no tunnels behind the frontier).
    ///   - `.preference` is absent when no store is registered or no candidate
    ///     carries a preference mark.
    ///   - `.locus` is absent when the request carries query text. The locus
    ///     column is the candidate's RANK in the frame's `eventTime DESC` slice,
    ///     and the pool is frame-filtered at step 5.5, so every surviving
    ///     candidate already satisfies the bitmap predicates: for a text query
    ///     the column measures recency, not relevance (COL-1: on a 13,817-drawer
    ///     import the newest 64-256 drawers took up to `weights.locus` of the
    ///     score for being new). Without query text the recency rank IS the
    ///     requested ordering (a structured browse), so the column stays.
    /// bm25, vector and the agreement bonus are never absent by this rule:
    /// they are supply lanes, not cold-path signal stores.
    internal func absentSignalColumns(
        in buffer: RecallCandidateBuffer, hasMatrix: Bool, hasQueryText: Bool
    ) -> Set<RecallSignalBudget.Column> {
        guard buffer.count > 0 else { return [] }
        func allZero(_ col: [Float]) -> Bool {
            for i in 0..<buffer.count where col[i] != 0 { return false }
            return true
        }
        func noneScored(_ col: [Float]) -> Bool {
            for i in 0..<buffer.count where !col[i].isNaN { return false }
            return true
        }
        var absent: Set<RecallSignalBudget.Column> = []
        if hasQueryText { absent.insert(.locus) }
        // The encoder columns read NaN where they were not scored; a column
        // no row was scored for has no measurement.
        if noneScored(buffer.span) { absent.insert(.span) }
        if noneScored(buffer.cross) { absent.insert(.cross) }
        if !hasMatrix || allZero(buffer.fieldFit) { absent.insert(.fieldFit) }
        if !hasMatrix || (allZero(buffer.coOccurrence) && allZero(buffer.temporal)) {
            absent.insert(.matrix)
        }
        if allZero(buffer.graph) { absent.insert(.graph) }
        if allZero(buffer.preference) { absent.insert(.preference) }
        return absent
    }
}
