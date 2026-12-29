// RecallFetchPlan.swift — GeniusLocusKit
//
// The PLAN stage of the union-best recall: plan, fetch,
// compute, select. The plan decides, before any read, which signals the
// request's technique needs: which lanes PROPOSE candidates and to what
// depth, which columns are FILLED for every pool row, how much of the pool
// the cross column scores, and which rows need their body read. The fetch
// stage (GeniusLocusKit+recallFetch.swift) reads exactly those cells, once each, into one
// `RecallFetched`; the compute stage builds the buffer from it; the Ranker
// selects.
//
// A TECHNIQUE is a formula under its resolved parameters plus the lanes it
// proposes from. One request carries one technique; under the developer
// signal log it carries every formula of the library, and the needs table is
// the union of their cells. Two techniques on one call share one fetch.
//
// The cells name the reads the result depends on and drop the reads it
// does not need:
//   - The frame scan (`locus`) proposes only without a question (time is
//     data on the row, never a weight or a supply). Under
//     a question it runs only to supply a named scope (`.inWing` / `.idIn`)
//     to the lexical lane, and then proposes nothing.
//   - The lexical, Hamming, dense and matrix, graph-score and preference
//     columns are filled for every pool row: they are min-max normalised over
//     the pool and printed in every returned hit's explanation, and the
//     matrix column moves the union profile (and with it the MMR's λ).
//   - The span column is filled for every pool row only when something reads
//     the whole column: the formula (`readsSpan`), the developer log, the
//     `.matrixAware` budget (span presence decides the redistribution factor
//     the MMR's similarity term is scaled by), or the cross column (the cross
//     pool orders rows by their best lane rank, span included). Otherwise the
//     returned rows alone are scored after selection, for their evidence.
//   - Ratings are read for `weighted` and under the log (the log scores
//     `weighted` for every row; without them its rating term reads 0).
//   - Bodies are read for tied rows (the content tie-break), for the cross
//     rows, for the MMR under a `.full` frame, and for the returned rows.

import Foundation
import LocusKit
import SynapseKit

/// The plan of one union-best recall: its techniques, the one whose order is
/// returned, the union of their cells, and the fetch key.
struct RecallFetchPlan: Sendable {
    let techniques: [RecallTechnique]
    /// Index into `techniques` of the technique whose order is returned.
    let selected: Int
    /// The union of every technique's cells.
    let needs: RecallNeeds
    let frontierK: Int
    let fetchKey: RecallFetchKey
    /// Stages the plan records: `recall_formula_by_door` when the door's
    /// nibble holds a reserved value and was refused.
    let degradedStages: [String]

    /// The technique whose order is returned.
    var selectedTechnique: RecallTechnique { techniques[selected] }

    /// Everything `make` reads. Pure values: the plan makes no read.
    struct Inputs: Sendable {
        var frontierK: Int
        var scoring: GLKRecallScoring
        var hydration: LocusKit.HydrationLevel
        /// The Shape's formula and parameter overrides.
        var shapeFormula: RecallFormula?
        var shapeParameters: [String: Float]
        /// The request's door (`GLKRecallRequest.door`).
        var door: String?
        /// The manifest's `recall_formula_by_door` word, when provisioned.
        var byDoor: Int64?
        /// The manifest's `recall_formula` and `recall_formula_params`.
        var manifestFormula: RecallFormula?
        var manifestParameters: [String: Float]
        /// The developer signal log is armed for this request.
        var developerLog: Bool
        /// The request carries a rerank directive of `apply`.
        var rerankApply: Bool
        var corpusPresent: Bool
        var vectorStorePresent: Bool
        /// The request has non-empty query text.
        var hasQueryText: Bool
        /// The sketch embedded the query (Lane A engram).
        var queryEngramPresent: Bool
        /// The query has a structural fingerprint (Lane B probe).
        var queryFingerprintPresent: Bool
        /// The frame's chain names a scope (`.inWing` / `.idIn`).
        var scopeNamed: Bool
        /// A span encoder is registered and `signal:encoder` is not 0.
        var spanAvailable: Bool
        var fetchKey: RecallFetchKey
        /// The coordinator's lexical depth (`GeniusLocusKit.lexicalDepth`):
        /// the bm25 proposal depth and how deep the lexical read goes.
        var lexicalDepth: Int
    }
}
