// A thread-safe call counter, shared by the unit and integration Core AI call gate suites.
import Foundation

public final class CallCount: @unchecked Sendable {
    private let lock = NSLock()
    private var count = 0
    public init() {}
    public var value: Int { lock.withLock { count } }
    public func add() { lock.withLock { count += 1 } }
}
