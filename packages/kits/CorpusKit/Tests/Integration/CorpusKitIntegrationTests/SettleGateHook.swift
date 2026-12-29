// Holds a young-basis settle at its reindex gate hook until a test releases it.
actor SettleGateHook {
    private var entered = false
    private var finished = false
    private var waiter: CheckedContinuation<Bool, Never>?
    private var releaseWaiter: CheckedContinuation<Void, Never>?

    func hook() async {
        guard !entered else { return }
        entered = true
        waiter?.resume(returning: true)
        waiter = nil
        await withCheckedContinuation { releaseWaiter = $0 }
    }

    func indexFinished() {
        finished = true
        waiter?.resume(returning: false)
        waiter = nil
    }

    func waitForEntryOrFinish() async -> Bool {
        if entered { return true }
        if finished { return false }
        return await withCheckedContinuation { waiter = $0 }
    }

    func release() {
        releaseWaiter?.resume()
        releaseWaiter = nil
    }
}
