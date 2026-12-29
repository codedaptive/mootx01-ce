// CorpusContentEngine test hook for ChunkClockRefusalTests' content fixture.

import QueueKit
@testable import CorpusKit

extension CorpusContentEngine {
    /// Installs a queue without mounting the drain worker, so a test drives each pass
    /// by hand. Named apart from the busy-store fixture's `_testInstallQueue`, so the two do not clash.
    func _refusalTestInstallQueue(_ queue: QueueKit) {
        ingestQueue = queue
    }
}
