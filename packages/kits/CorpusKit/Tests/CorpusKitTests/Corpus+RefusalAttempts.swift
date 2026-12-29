// Corpus test hook for ChunkClockRefusalTests: counts preparation attempts per source.

@testable import CorpusKit

extension Corpus {
    /// Observe the preparation boundary without selecting the failure hook's serial path.
    func observeRefusalAttempts(_ attempts: ChunkClockRefusalTests.RefusalCallCounter) {
        _ingestAttemptObserver = { attempts.next($0) }
    }
}
