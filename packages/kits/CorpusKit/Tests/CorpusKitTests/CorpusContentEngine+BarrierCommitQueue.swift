import PersistenceKit
import QueueKit

@testable import CorpusKit

extension CorpusContentEngine {
    /// Install a queue without a worker. The test hand-drives the drain pass. When the
    /// queue's file is named, the engine also gets the committed reader that
    /// `mountIngestQueue` opens on a SQLite queue file.
    func _testInstallBarrierCommitQueue(
        _ queue: QueueKit, committedOn queueFile: (any Storage)? = nil
    ) async throws {
        ingestQueue = queue
        if let queueFile {
            ingestCommittedQueue = try await Self.committedQueueReader(on: queueFile.configuration)
        }
    }
}
