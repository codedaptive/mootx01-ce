// Storage+BulkWriteOptions.swift
//
// The protocol default of `Storage.withBulkWrites(options:_:)`: a backend that
// does not override it ignores the options and runs its `withBulkWrites(_:)`
// bracket, which is always correct (an option permits a relaxation, never
// requires one).

public extension Storage {
    /// Default: ignore `options` and run `body` in `withBulkWrites(_:)`.
    func withBulkWrites<T: Sendable>(
        options: BulkWriteOptions,
        _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await withBulkWrites(body)
    }
}
