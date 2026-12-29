#if os(macOS) && canImport(CoreAI)
import CorpusKitProviders
import Foundation

/// Counts the guard's log reads; the engine rung is the only guarded one.
public final class Reads: @unchecked Sendable {
    private let lock = NSLock()
    private var value = 0
    public init() {}
    public var count: Int { lock.withLock { value } }
    public func reader(_ messages: [String]) -> CoreAIEngineGuard.LogReader { { _ in self.lock.withLock { self.value += 1 }; return messages } }
}
#endif
