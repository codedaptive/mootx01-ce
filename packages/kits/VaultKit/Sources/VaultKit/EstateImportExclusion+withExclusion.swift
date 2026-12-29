import Foundation

extension EstateImportExclusion {
    /// Runs `body` while holding the exclusion for `estate`, and releases it when `body`
    /// returns or throws, including a `CancellationError` from a cancelled task.
    ///
    /// `nonisolated(nonsending)` on the method and on `body` keeps both on the caller's
    /// executor, so `body` can be a non-Sendable closure that mutates the caller's locals and
    /// returns a non-Sendable value: nothing crosses an isolation boundary.
    ///
    /// Not reentrant: `body` must not take the exclusion for the same estate again.
    nonisolated(nonsending) func withExclusion<T>(
        _ estate: UUID,
        _ body: nonisolated(nonsending) () async throws -> T
    ) async throws -> T {
        try await acquire(estate)
        defer { release(estate) }
        return try await body()
    }
}
