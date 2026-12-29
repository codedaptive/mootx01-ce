// SparseHit.swift
//
// Sparse-lane search result. Additive-only: a new field has a default value in
// every initialiser, so existing call sites do not break. Fields are added in
// this file, never locally in a consuming lane.
//
// SparseHit.impact is Float (the engine surface; quantised internally, exposed
// as Float for consumer ergonomics).

import Foundation

// MARK: - SparseHit

/// One result from a sparse-lane (BM25 / SPLADE) search.
///
/// The `impact` is the float score as exposed to consumers — the
/// quantised integer score divided back by QUANT_SCALE. This is a
/// display/fusion surface value, not the integer used internally for
/// ranking (which is Int32 and lives inside the inverted index engine).
///
/// Fusion reads `impact` to compute per-lane contributions
/// in `FusedHit.perLane`. Dense-first selection uses `SparseHit` as
/// the sparse-lane half of the per-lane score the dense-first spec
/// requires to flow up the channel.
///
/// Thread-safety: value type, Sendable.
public struct SparseHit: Sendable, Equatable {

    /// Item identifier of the matching record.
    public let itemID: String

    /// Normalised impact score in human-readable float units.
    /// impact = integer_score / QUANT_SCALE. For BM25, this is
    /// approximately the BM25 contribution. Higher = more relevant.
    ///
    /// Stored as Float (not Double) because the RRF fusion step
    /// uses Float throughout and precision beyond ~7 significant
    /// figures is not meaningful at the fused-score level.
    public let impact: Float

    /// Designated initialiser.
    ///
    /// New fields must have defaults.
    public init(itemID: String, impact: Float) {
        self.itemID = itemID
        self.impact = impact
    }
}
