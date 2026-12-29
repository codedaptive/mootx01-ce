struct FIFOSlots: Sendable {
    let capacity: Int
    private(set) var inUse = 0
    private var waiters: [CheckedContinuation<Void, Never>] = []

    init(capacity: Int) {
        self.capacity = capacity
    }

    mutating func acquireOrEnqueue(_ continuation: CheckedContinuation<Void, Never>) -> Bool {
        guard inUse >= capacity else {
            inUse += 1
            return true
        }
        waiters.append(continuation)
        return false
    }

    mutating func release() -> CheckedContinuation<Void, Never>? {
        guard waiters.isEmpty else { return waiters.removeFirst() }
        inUse = max(inUse - 1, 0)
        return nil
    }

    var waiterCount: Int { waiters.count }
}
