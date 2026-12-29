import CorpusKit
import EideticLib
import Foundation
import MootProductIdentity
import LocusKit
import OSLog
import SubstrateML

public extension GeniusLocusKit {
    // MARK: - awaitEncodeDrain (P5 consumer)

    /// Block until the estate's Corpus ingest queue has fully drained — every
    /// enqueued drawer has been ingested and replied — then return.
    ///
    /// Delegates to `CorpusContentEngine.awaitIngestDrain(timeout:)` (the encode
    /// pipeline lives in CorpusKit). Returns promptly when the queue is already
    /// empty and does not hang on an empty queue. This is the signal a bulk
    /// caller (importer, gauntlet) or an acceptance test uses to know that a
    /// batch of regular writes has become semantically searchable.
    ///
    /// Returns immediately if no Corpus is registered for the estate (e.g. a
    /// `.locusOnly` estate, or an estate provisioned before the intake wiring) —
    /// there is nothing to drain.
    ///
    /// - Parameters:
    ///   - handle: The estate whose encode queue to await.
    ///   - timeout: The no-progress window, not a total deadline. The content
    ///     engine re-arms the wait when the encode stream shows progress:
    ///     completed jobs, and phases of a batch that completed one, count
    ///     only when their ticks follow the most recent busy-failed pass. A
    ///     slow-but-progressing drain (CPU-starved by a fully parallel test
    ///     suite) does not time out while a genuine hang still fails fast.
    ///     Defaults to 30 s.
    /// - Throws: `CorpusKitError.drainTimeout(pending:inFlight:)` if the stream
    ///   makes no observable progress in the window; the error propagates
    ///   unchanged. Other queue and publication errors are unchanged.
    func awaitEncodeDrain(
        for handle: EstateHandle,
        timeout: Duration = .seconds(30)
    ) async throws {
        // A recall's cached fetch never outlives this write: bumped at entry and exit.
        bumpRecallGeneration(handle)
        defer { bumpRecallGeneration(handle) }
        try await corpusKits[handle]?.awaitIngestDrain(timeout: timeout)
    }
}
