public actor ProxyConcurrencyGate {
    public let maxConcurrent: Int
    private var slots: FIFOSlots

    public init(maxConcurrent: Int) {
        self.maxConcurrent = maxConcurrent
        self.slots = FIFOSlots(capacity: maxConcurrent)
    }

    public func acquire() async {
        await withCheckedContinuation { (continuation: CheckedContinuation<Void, Never>) in
            if slots.acquireOrEnqueue(continuation) {
                continuation.resume()
            }
        }
    }

    public func release() {
        slots.release()?.resume()
    }

    public var currentInFlight: Int { slots.inUse }

    var waiterCount: Int { slots.waiterCount }
}
