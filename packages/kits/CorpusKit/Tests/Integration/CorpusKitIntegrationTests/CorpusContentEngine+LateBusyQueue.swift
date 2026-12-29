import QueueKit
@testable import CorpusKit

extension CorpusContentEngine {
    func _testInstallLateBusyQueue(_ queue: QueueKit) {
        ingestQueue = queue
    }
}
