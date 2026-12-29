import Foundation
import Synchronization

/// Test seam for the one-decode-per-wing cost guard. Bind a probe with
/// `WingLexiconDecodeProbe.$current.withValue(probe) { ... }`; every
/// counts-row checkpoint decode a `WingLexiconStore` makes in that task adds
/// one. Unbound (production) the store reads one task-local and records nothing.
/// SPI `Testing`: not part of the published surface.
@_spi(Testing) public final class WingLexiconDecodeProbe: Sendable {
    @TaskLocal public static var current: WingLexiconDecodeProbe?
    private let count = Mutex(0)
    public init() {}
    /// Checkpoint decodes recorded so far.
    public var decodes: Int { count.withLock { $0 } }
    func record() { count.withLock { $0 += 1 } }
}
