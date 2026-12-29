// RecallRankContext.swift — GeniusLocusKit

import Foundation

/// Everything the Ranker needs beyond the rows: the formula, its parameters,
/// the inputs the `weighted` formula reads (budget, lane weights, the dense
/// discrimination factor, the pinned flags and tournament ratings), the lane
/// weights the `rrf` formula reads, and the log destination.
struct RecallRankContext {
    /// The formula to apply.
    var formula: RecallFormula
    /// The formula's resolved parameter table (defaults overridden by the
    /// manifest, overridden by the Shape).
    var parameters: [String: Float]
    /// The caller's scoring strategy, for the explainer and the log.
    var scoring: GLKRecallScoring
    /// The query text, for the log line. Empty when the request has none.
    var query: String
    /// The resolved per-column budget (`weighted` only). `nil` on paths that
    /// never resolve one; `weighted` then uses `RecallWeights.uniform`.
    var budget: RecallSignalBudget?
    /// The Shape lane-weight resolver (`weighted` and `rrf`): shape-explicit,
    /// else provisioned, else the key's default.
    var laneWeight: (String) -> Float
    /// The dense discrimination factor (`weighted`, `discriminative`), 1.0
    /// when the dense lane was contrastive or absent.
    var denseDiscriminationFactor: Float
    /// Per-slot pinned flag (`weighted`: the pinned bonus).
    var pinned: [Bool]
    /// Per-slot tournament rating (`weighted`: the rating term).
    var rating: [Float]
    /// The lane keys the `rrf` formula fuses, in the order their weights are
    /// applied; each key names a `rows.laneRank` list.
    var rrfLanes: [String]
    /// The recall signal log path (developer builds; RecallSignalLog.swift),
    /// or `nil` when no log is configured. Always `nil` in a shipping build:
    /// nothing there can configure one.
    var logPath: String?
    /// The run id the log's query header carries (developer builds), or
    /// `nil`.
    var logRunID: String?
    /// Each voting dense provider's normalised cosine per id, for the log
    /// (filled in developer builds only).
    var denseSignals: [String: [String: Float]]
}
