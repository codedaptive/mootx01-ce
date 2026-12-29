// The budget the LSA basis retrain runs under, for `reindexCorpus` and for a
// host that runs the retrain outside it.

import CorpusKit

extension GeniusLocusKit {
    /// The budget a basis retrain on this coordinator runs under: the test
    /// override when one is set (`setRetrainingBudgetOverride(_:)`), else the
    /// backstops.
    ///
    /// BACKSTOPS AGAINST THE ABSURD, not working limits. The dense basis must
    /// be learned from every document, so the retrain is never capped in
    /// normal use: if the data is there it is processed. Ten million
    /// documents is more than an order of magnitude past a decade of heavy
    /// filing plus palace imports; a retrain running past a day on a daily
    /// cadence is a broken system, not a slow one. Thirty sweeps is the SVD's
    /// fixed iteration count. An estate that reaches the document backstop is
    /// declared LSA-degraded on every estate ping
    /// (`lsaRetrainingDocumentBackstop`).
    ///
    /// A host that runs the retrain outside `reindexCorpus` reads its budget
    /// here, so both paths stop at the same backstops; the deadline is a day
    /// from this call.
    public func retrainingBudget() -> RetrainingBudget {
        retrainingBudgetOverride ?? RetrainingBudget(
            maxDocuments: Self.lsaRetrainingDocumentBackstop,
            maxSweeps: 30,
            deadline: ContinuousClock.now.advanced(by: .seconds(24 * 60 * 60)))
    }
}
