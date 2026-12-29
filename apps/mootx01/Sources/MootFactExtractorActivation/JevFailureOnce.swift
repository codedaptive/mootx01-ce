import FactExtractionKitProviders
import Foundation

/// Remembers which kinds of Jev failure an extractor has logged, so an
/// offline machine logs one line rather than one per fact.
final class JevFailureOnce: @unchecked Sendable {
    private let lock = NSLock()
    private var seen: Set<String> = []
    /// True the first time `failure`'s kind is seen.
    func first(_ failure: JevJudgeFailure) -> Bool {
        lock.withLock { seen.insert(failure.description).inserted }
    }
}
