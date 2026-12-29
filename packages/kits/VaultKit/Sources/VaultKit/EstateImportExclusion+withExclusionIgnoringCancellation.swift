import Foundation

extension EstateImportExclusion {
    /// Runs `body` while holding the exclusion for `estate`, taken in FIFO order like
    /// `withExclusion`, and releases it when `body` returns or throws. A cancellation of the
    /// calling task while it waits neither throws nor gives up its place in the queue.
    ///
    /// This is for an import's tail: it runs after the import's writes have landed, so a
    /// cancelled task must still write its audit receipt. The
    /// write-window hold uses `withExclusion` and stays cancel-safe, because nothing is
    /// written yet when it waits.
    ///
    /// `nonisolated(nonsending)` keeps the method and `body` on the caller's executor, as in
    /// `withExclusion`. Not reentrant: `body` must not take the exclusion for `estate` again.
    nonisolated(nonsending) func withExclusionIgnoringCancellation<T>(
        _ estate: UUID,
        _ body: nonisolated(nonsending) () async throws -> T
    ) async throws -> T {
        try await acquireIgnoringCancellation(estate)
        defer { release(estate) }
        return try await body()
    }
}
