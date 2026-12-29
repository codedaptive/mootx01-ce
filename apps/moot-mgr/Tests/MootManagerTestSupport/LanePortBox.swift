import Foundation

final class LanePortBox: @unchecked Sendable {
    private let lock = NSLock()
    private var value: UInt16? = 12345
    func read() -> UInt16? {
        lock.lock()
        defer { lock.unlock() }
        return value
    }
    func set(_ port: UInt16?) {
        lock.lock()
        value = port
        lock.unlock()
    }
}
