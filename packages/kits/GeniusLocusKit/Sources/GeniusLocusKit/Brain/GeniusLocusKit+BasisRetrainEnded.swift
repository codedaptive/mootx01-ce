// The exit hook of a basis retrain, for `reindexCorpus` and for a host that
// runs the retrain outside it.

extension GeniusLocusKit {
    /// A basis retrain on `handle` has ended, completed, degraded or thrown:
    /// raises the recall generation again, so no recall's cached fetch made
    /// during the retrain is served after it.
    public func basisRetrainEnded(_ handle: EstateHandle) {
        bumpRecallGeneration(handle)
    }
}
