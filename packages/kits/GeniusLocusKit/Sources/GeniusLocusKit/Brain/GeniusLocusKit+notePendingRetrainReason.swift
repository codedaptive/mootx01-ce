extension GeniusLocusKit {
    func notePendingRetrainReason(_ reason: RetrainBasisReason, in handle: EstateHandle) {
        if pendingRetrainReasons[handle] == nil || reason == .vocabularyDrift {
            pendingRetrainReasons[handle] = reason
        }
    }
}
