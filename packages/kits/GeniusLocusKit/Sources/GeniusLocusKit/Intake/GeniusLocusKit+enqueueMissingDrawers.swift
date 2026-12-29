import Foundation

public extension GeniusLocusKit {
    /// Queues an encode job for every drawer the Corpus has not indexed, and
    /// rolls up the Merkle roots those drawers feed.
    ///
    /// Sweeps the drawers among `among` (every active drawer when nil) for ones
    /// with no index state and no live encode job, queues their jobs on the
    /// encode stream in passes of at most `reindexMaxJobs`, then rolls up the
    /// Merkle roots of the rooms and wings those drawers live in plus the
    /// estate root (the whole tree when `among` is nil).
    ///
    /// It only queues: it never awaits the encode barrier, never drains the
    /// queue, never retrains the embedding basis and writes no
    /// reindex-complete marker. The resident drain worker encodes the jobs.
    /// When nothing is missing it queues nothing and rolls nothing up.
    ///
    /// - Parameters:
    ///   - handle: The open estate to sweep.
    ///   - among: The drawer IDs the caller is responsible for; nil sweeps
    ///     every active drawer.
    ///   - now: The write instant of every queued job and of the full-tree
    ///     rollup.
    /// - Returns: A report whose `enqueued` is the number of encode jobs queued
    ///   (drawers a live job covers at pass time, or indexed since the sweep,
    ///   are skipped) and whose `missing` is the size of the missing set the
    ///   sweep found; both are 0 for an estate with no Corpus or with nothing
    ///   missing.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` when the handle is not in
    ///   the registry, or when the estate is closed or reopened between passes
    ///   or before the rollup; any sweep, enqueue or rollup error.
    func enqueueMissingDrawers(handle: EstateHandle, among: Set<String>?, now: Date) async throws -> MissingDrawersReport {
        guard let passes = try await enqueueMissingInPasses(handle: handle, among: among, now: now, afterPass: { _ in }) else {
            return MissingDrawersReport(enqueued: 0, missing: 0)
        }
        return MissingDrawersReport(enqueued: passes.enqueued, missing: passes.missing)
    }
}
