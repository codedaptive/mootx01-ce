// The sub-span window budget test seam: lowers this coordinator's
// `subSpanWindowBudget` so a test can cross the over-budget path of unionBest
// step 5.8, which the default of 1,024 windows makes cost more than 1,024
// windows of text to reach.

import CorpusKit

extension GeniusLocusKit {
    /// The budget unionBest step 5.8 hands `scoreSubSpans`: the CorpusKit
    /// default record cap with this coordinator's `subSpanWindowBudget` as the
    /// window count.
    var subSpanBudget: SubSpanBudget {
        SubSpanBudget(maxRecordBytes: SubSpanBudget.defaultMaxRecordBytes, maxWindows: subSpanWindowBudget)
    }

    /// Test seam: sets this coordinator's sub-span window budget, the most
    /// sub-span windows one step 5.8 scoring call embeds. The record cap stays
    /// at the CorpusKit default, and other coordinators keep
    /// `SubSpanBudget.defaultMaxWindows`. The integration tests reach it with
    /// `@testable import GeniusLocusKit`.
    ///
    /// - Precondition: `windows >= 1`; a budget of 0 scores no candidate.
    func setSubSpanWindowBudgetForTests(_ windows: Int) {
        precondition(windows >= 1, "sub-span window budget must be at least 1 (a budget of 0 scores no candidate)")
        subSpanWindowBudget = windows
    }
}
