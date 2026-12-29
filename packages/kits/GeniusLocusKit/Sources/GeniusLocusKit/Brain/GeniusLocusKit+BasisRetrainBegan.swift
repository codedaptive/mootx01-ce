// The entry hook of a basis retrain, for `reindexCorpus` and for a host that
// runs the retrain outside it.

extension GeniusLocusKit {
    /// A basis retrain on `handle` starts: raises the recall generation, so
    /// no recall's cached fetch outlives the retrain's writes, and records
    /// the duty census's audit cursor as it stands now, which
    /// `recordRetrainOutcome(_:completed:)` compares with the cursor at the
    /// end to see whether a census fold ran during the retrain.
    ///
    /// Pair it with `basisRetrainEnded(_:)` on every exit, a throw included.
    public func basisRetrainBegan(_ handle: EstateHandle) {
        bumpRecallGeneration(handle)
        // updateValue keeps a nil cursor as an entry: "no cursor at entry"
        // is a recorded state, distinct from "no retrain began".
        retrainEntryCensusCursors.updateValue(dutyCensusByHandle[handle]?.cursor, forKey: handle)
    }
}
