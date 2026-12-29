extension InvertedIndexStore {
    func takeReadPoint(token: UInt64) -> Bool {
        guard token == asideToken, asideBytes != nil, openWrites == 0 else { return false }
        readPointHeld = true
        readPointPending = false
        return true
    }

    func waitForReadPoint(token: UInt64) async -> Bool {
        guard token == asideToken, asideBytes != nil else { return false }
        readPointPending = true
        if openWrites > 0 {
            await withCheckedContinuation { zeroWritesWaiters.append($0) }
        }
        return token == asideToken && asideBytes != nil
    }

    private func releaseReadPoint() {
        readPointHeld = false
        readPointPending = false
        for writer in heldWriters { writer.resume() }
        heldWriters.removeAll()
    }

    func openAsideLog(token: UInt64) -> Bool {
        guard token == asideToken, asideBytes != nil else { return false }
        if readPointHeld {
            asideLog = BM25AsideLog(token: token, changes: [])
            releaseReadPoint()
        }
        return true
    }

    func closeAside(token: UInt64) {
        guard asideToken == token, asideBytes != nil else { return }
        asideLog = nil
        asideBytes = nil
        residentMemoryLedger.release(owner: ledgerOwner, key: Self.asideKey)
        releaseReadPoint()
    }

    func loggedChanges(token: UInt64, from offset: Int) -> [KeywordPostingsChange]? {
        guard let asideLog, asideLog.token == token else { return nil }
        return Array(asideLog.changes.dropFirst(offset))
    }

    func publishCaughtUp(_ index: consuming BM25ResidentIndex, token: UInt64, from offset: Int) -> Bool {
        guard let log = asideLog, log.token == token else { return false }
        for change in log.changes.dropFirst(offset) {
            guard index.apply(change) else {
                closeAside(token: token)
                return false
            }
        }
        closeAside(token: token)
        guard reserve(bytes: index.heldFootprint) else {
            refusedToken = token
            return false
        }
        counts = index.corpusCounts
        resident = index
        coldBuildDone = true
        dropPending = false
        residency = .resident
        return true
    }
}
