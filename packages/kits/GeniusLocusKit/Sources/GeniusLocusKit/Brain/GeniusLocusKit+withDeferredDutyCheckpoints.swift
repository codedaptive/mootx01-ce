import Foundation
import CorpusKitProviders
import LocusKit
import MootProductIdentity
import OSLog
import QueueKit
import SubstrateTypes

public extension GeniusLocusKit {
    /// WAL pages a duty's writes may leave in the estate and queue files before
    /// SQLite checkpoints them (about 128 MB at 4 KB pages). At the default
    /// 1000 a drain batch on a large estate crosses the threshold in nearly
    /// every commit, since each commit dirties hundreds of scattered B-tree
    /// pages, so every commit would pay a checkpoint that copies those pages
    /// into a many-gigabyte file and fsyncs it. Deferred to this bound, one
    /// checkpoint folds many batches' commits, and a page several of them
    /// rewrote (lane rows, index interiors, queue pages) is copied once.
    static let dutyCheckpointWALPages = 32_768

    /// Run `body` with the checkpoints of the estate file and the queue file
    /// deferred to `dutyCheckpointWALBound` (`dutyCheckpointWALPages` in
    /// production; `Storage.withDeferredCheckpoints`). Covers every connection
    /// a duty writes through: the estate storage carries LocusKit, the Corpus
    /// and its shared VectorStore (one connection), and the duty queue and its
    /// checkpoint rows share the queue storage. A bulk-write bracket opened
    /// inside (the retrain duty's re-embed) takes this bound. Brackets nest,
    /// so a span batch run inside a drain keeps the outer threshold. Other
    /// connections keep reading both files throughout.
    ///
    /// A handle not in the registry (closed, never opened on this kit, or
    /// mid-close: `close` drops the registry entry before the storage)
    /// throws `GeniusLocusKitError.estateNotOpen` before `body` runs.
    func withDeferredDutyCheckpoints<T: Sendable>(
        _ handle: EstateHandle, _ body: @Sendable @escaping () async throws -> T
    ) async throws -> T {
        let estateStorage = try openStorage(handle)
        let walPages = dutyCheckpointWALBound
        let estateBody: @Sendable () async throws -> T = {
            try await estateStorage.withDeferredCheckpoints(walPages: walPages, body)
        }
        // The estate is open here, so a queue that cannot be mounted (its
        // in-memory schema failed) only loses the queue file's deferral: the
        // body still runs with the estate file's checkpoints deferred.
        guard let checkpoints = try? await factCheckpoints(handle) else { return try await estateBody() }
        return try await checkpoints.withDeferredCheckpoints(walPages: walPages, estateBody)
    }

    /// Lower the WAL bound duty batches defer checkpoints to (default
    /// `dutyCheckpointWALPages`), a test seam: a small estate's finisher
    /// crosses a small bound, so a test can watch the log stay within it.
    func setDutyCheckpointWALPages(_ pages: Int) {
        dutyCheckpointWALBound = pages
    }
}
