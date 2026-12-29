extension InvertedIndexStore {
    func finishWrites() {
        finishedSessions &+= 1
        openWrites = max(0, openWrites - 1)
        guard openWrites == 0 else { return }
        for waiter in zeroWritesWaiters { waiter.resume() }
        zeroWritesWaiters.removeAll()
    }
}
