import Foundation

final class ProviderCounter: @unchecked Sendable {
    private let lock = NSLock()
    private var reads = 0

    func now() -> Date {
        lock.lock()
        reads += 1
        lock.unlock()
        return Date(timeIntervalSince1970: 4_102_444_800)
    }

    var count: Int {
        lock.lock()
        defer { lock.unlock() }
        return reads
    }
}
