extension InvertedIndexStore {
    nonisolated func catchUpAndPublish(_ index: BM25ResidentIndex, token: UInt64) async -> Bool {
        var candidate = index
        var offset = 0
        while let changes = await loggedChanges(token: token, from: offset) {
            if changes.count <= bm25ReplayRemainder {
                return await publishCaughtUp(candidate, token: token, from: offset)
            }
            for change in changes {
                guard candidate.apply(change) else {
                    await closeAside(token: token)
                    return false
                }
            }
            offset += changes.count
        }
        return false
    }
}
