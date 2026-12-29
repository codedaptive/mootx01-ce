extension InvertedIndexStore {
    func beginWrites() async {
        while readPointHeld || readPointPending {
            await withCheckedContinuation { heldWriters.append($0) }
        }
        openWrites += 1
    }
}
