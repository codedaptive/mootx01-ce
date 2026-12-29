#if os(macOS)
import Darwin
import Foundation

final class GateLivenessEvents: @unchecked Sendable {
    private let lock = NSLock()
    private let terminated = DispatchSemaphore(value: 0)
    private var storage: [GateLivenessEvent] = []
    private var threadStorage: [UInt32] = []

    func append(_ event: GateLivenessEvent) {
        lock.withLock {
            storage.append(event)
            threadStorage.append(pthread_mach_thread_np(pthread_self()))
        }
        if case .terminate = event { terminated.signal() }
    }

    func waitForTermination() -> Bool { terminated.wait(timeout: .now() + 10) == .success }
    var value: [GateLivenessEvent] { lock.withLock { storage } }
    var threads: [UInt32] { lock.withLock { threadStorage } }
}
#endif
