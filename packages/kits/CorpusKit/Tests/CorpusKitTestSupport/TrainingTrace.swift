import Foundation

/// The calls every spy in one test records, in order. Shared, so both slots write one trace.
public final class TrainingTrace: @unchecked Sendable {
    // @unchecked: `recorded` is guarded by `lock`.
    private let lock = NSLock()
    private var recorded: [TrainingCall] = []

    public init() {}

    public func record(_ call: TrainingCall) {
        lock.lock()
        defer { lock.unlock() }
        recorded.append(call)
    }

    public func reset() {
        lock.lock()
        defer { lock.unlock() }
        recorded.removeAll()
    }

    public var calls: [TrainingCall] {
        lock.lock()
        defer { lock.unlock() }
        return recorded
    }
}
