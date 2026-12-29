import Synchronization

public final class ConcurrencyGate: @unchecked Sendable {
    public let maxConcurrent: Int
    public let maxQueued: Int

    private let activeCount: Atomic<Int> = Atomic(0)
    private let semaphore: AsyncSemaphore
    let livenessMonitor = Mutex<GateLivenessMonitor?>(nil)

    public init(maxConcurrent: Int = 64, maxQueued: Int = 256) {
        self.maxConcurrent = maxConcurrent
        self.maxQueued = maxQueued
        self.semaphore = AsyncSemaphore(value: maxConcurrent)
    }

    public func tryEnqueue() -> Bool {
        let depth = activeCount.add(1, ordering: .relaxed).newValue
        if depth > maxConcurrent + maxQueued {
            _ = activeCount.add(-1, ordering: .relaxed)
            livenessMonitor.withLock { $0 }?.gateShed(maxConcurrent: maxConcurrent, maxQueued: maxQueued)
            return false
        }
        livenessMonitor.withLock { $0 }?.gateAdmitted()
        return true
    }

    public func waitForSlot() async {
        await semaphore.wait()
    }

    public func release() {
        _ = activeCount.add(-1, ordering: .relaxed)
        semaphore.signal()
        livenessMonitor.withLock { $0 }?.requestCompleted()
    }

    public var currentDepth: Int { activeCount.load(ordering: .relaxed) }

    var waiterCount: Int { semaphore.waiterCount }
}
