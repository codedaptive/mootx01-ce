// Records and releases the reindex publish hooks used by integration tests.
actor PassHookRecord {
    private(set) var order: [String] = []
    private(set) var firstFinished = false
    private(set) var secondFinished = false
    private var released = false
    private var releaseContinuation: CheckedContinuation<Void, Never>?

    func hook() async {
        let first = order.isEmpty
        order.append(first ? "pass1 publish hook" : "pass2 publish hook")
        if first && !released {
            await withCheckedContinuation { releaseContinuation = $0 }
        }
    }

    func release() {
        order.append("release pass1")
        released = true
        releaseContinuation?.resume()
        releaseContinuation = nil
    }

    func finishedFirst() { firstFinished = true }
    func finished() { secondFinished = true }
}
