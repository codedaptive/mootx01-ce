// RecallRanker.swift — GeniusLocusKit
//
// The one scoring site of every scored recall. A recall
// path's lanes PROPOSE candidates and fill the rows (`RecallCandidateBuffer`:
// one slot per candidate, every signal column scored for every slot, plus each
// lane's rank); the Ranker then takes those rows and a Shape, switches on the
// Shape's FORMULA, computes one score per row, hands the scores to the caller's
// selector (the union-best MMR, or a plain sort), writes the recall signal log
// when one is configured, and returns each row's id with its final rank.
//
// No recall path computes a `final` score of its own: the arithmetic lives in
// the formula library (`RecallRanker+score.swift`) and is pinned by the twin
// tests `RecallRankerTests.swift` and `recall_ranker_tests.rs`.
//
// A FORMULA is a function over the atomic columns, not a weight vector: two
// formulas may transform the same column differently (a log, a square, a rank
// position, a threshold) and combine the columns differently, because the
// relation a recall looks for and the length of the answer it expects change
// which arithmetic is right. Tunable constants inside a formula live in its
// parameter table (`RecallRankContext.parameters`, resolved from the Shape,
// then the estate manifest, then the formula's defaults), so an estate or a
// wing tunes a formula without a code change while the math stays in code
// where the conformance vectors can pin it.

import Foundation

/// The Ranker. Pure over its inputs; the only side effect is the log write.
enum RecallRanker {
    /// The fixed signal-agreement bonus magnitude of the `weighted` formula:
    /// `budget.agreement × 0.05 × popcount(sourceMask) / 5` (five primary
    /// candidate-supply lanes). The pinned bonus is capped at the same value.
    static let agreementBonus: Float = 0.05
}
