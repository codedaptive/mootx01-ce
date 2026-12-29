import Foundation
import Synchronization

/// Test seam for the per-change fold cost guard, reached with
/// `@testable import`. Bind a probe with
/// `WingLexiconFoldProbe.$current.withValue(probe) { ... }`; for each change
/// `foldMutations` applies, it adds the entries of that change's rollback
/// record: the pair values and term maps the change saved before writing
/// them. Unbound (production) the store reads one task-local per change and
/// records nothing.
final class WingLexiconFoldProbe: Sendable {
    @TaskLocal static var current: WingLexiconFoldProbe?
    private let count = Mutex(0)
    init() {}
    /// Rollback record entries so far.
    var pairEntries: Int { count.withLock { $0 } }
    func record(_ entries: Int) { count.withLock { $0 += entries } }
}
