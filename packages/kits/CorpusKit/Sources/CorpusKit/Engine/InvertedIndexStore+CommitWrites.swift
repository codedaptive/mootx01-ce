extension InvertedIndexStore {
    func commitWrites(_ changes: [KeywordPostingsChange]) {
        defer { finishWrites() }
        appendToAside(changes)
        guard let bytes = resident?.heldFootprint(after: changes) else {
            if counts != nil { applyCountsDeltas(changes) }
            return
        }
        guard reserve(bytes: bytes) else {
            counts = resident?.corpusCounts(after: changes)
            dropResident(refused: true)
            return
        }
        for (offset, change) in changes.enumerated() {
            guard resident?.apply(change) == true else {
                counts = resident?.corpusCounts(after: Array(changes[offset...]))
                dropResident(refused: false)
                return
            }
        }
        counts = resident?.corpusCounts
        if resident?.passesRebuildBound == true { rebuildScheduler?.scheduleRebuild() }
    }

    private func applyCountsDeltas(_ changes: [KeywordPostingsChange]) {
        for change in changes {
            guard let delta = change.countsDelta else {
                counts = nil
                return
            }
            counts?.add(delta)
        }
    }
}
