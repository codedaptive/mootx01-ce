import Foundation
import FactExtractionKit

/// The end of a pause and the key the service refused, shared by every copy
/// of one judge. A refused key is held for comparison only, never shown.
final class JevPause: @unchecked Sendable {
    private let lock = NSLock()
    private var until: Date?
    private var refused: JevKey?
    func isPaused(at now: Date) -> Bool { lock.withLock { until.map { now < $0 } ?? false } }
    func pause(until end: Date) { lock.withLock { until = end } }
    /// Ends a pause; a refused key stays refused.
    func clear() { lock.withLock { until = nil } }
    func reject(_ key: JevKey) { lock.withLock { refused = key } }
    func isRejected(_ key: JevKey) -> Bool { lock.withLock { refused == key } }
}
