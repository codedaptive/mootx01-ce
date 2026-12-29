// Records the durations a test's sleep seam is asked for, in call order. Shared by the unit and
// integration Core AI call gate suites.
import Foundation

public final class DurationRecorder: @unchecked Sendable {
    private let lock = NSLock()
    private var durations: [Duration] = []
    public init() {}
    public var values: [Duration] { lock.withLock { durations } }
    public func add(_ duration: Duration) { lock.withLock { durations.append(duration) } }
}
