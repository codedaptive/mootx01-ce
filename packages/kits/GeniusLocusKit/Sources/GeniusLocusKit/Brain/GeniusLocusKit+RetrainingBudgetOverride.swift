// The retraining budget test seam: lets a test reach the degraded retrain
// (a backstop reached, the serving basis kept), which the production
// backstops (ten million documents, a day) make unreachable in a test.

import CorpusKit

extension GeniusLocusKit {
    /// Test seam: `reindexCorpus` retrains every estate of this coordinator
    /// under `budget` instead of its backstop budget; nil restores the
    /// backstops.
    func setRetrainingBudgetOverride(_ budget: RetrainingBudget?) {
        retrainingBudgetOverride = budget
    }
}
