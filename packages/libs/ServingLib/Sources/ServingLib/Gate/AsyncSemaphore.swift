import Foundation

final class AsyncSemaphore: @unchecked Sendable {
    private let lock = NSLock()
    private var slots: FIFOSlots

    init(value: Int) {
        self.slots = FIFOSlots(capacity: value)
    }

    func wait() async {
        await withCheckedContinuation { (continuation: CheckedContinuation<Void, Never>) in
            if lock.withLock({ slots.acquireOrEnqueue(continuation) }) {
                continuation.resume()
            }
        }
    }

    func signal() {
        lock.withLock { slots.release() }?.resume()
    }

    var waiterCount: Int { lock.withLock { slots.waiterCount } }
}
