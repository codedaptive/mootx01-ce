import GeniusLocusKit

/// The order `mootx01 drain` pays its row-debt duties in.
enum DrainSettleOrder {
    static let kinds: [DutyKind] = [
        .rootRebuild, .spanEncode, .subjectBackfill, .factExtraction, .chestRebin, .anomalySweep,
        .wingLexicon, .roomTopics, .latticeScore,
    ]
}
