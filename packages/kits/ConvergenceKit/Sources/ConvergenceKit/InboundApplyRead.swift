import Foundation

/// The read side of an inbound apply (CONVERGENCEKIT_SPEC B-12, replay
/// classification). Every storage read an engine's `applyInbound` makes before
/// the write that applies the record runs through `run`, which rethrows any
/// error as `SyncError.transportFailure`. Skew replay drops a held record only
/// when the storage refuses the applying write (`StorageError.constraintViolation`
/// thrown by that write); a read error therefore must not reach the replay
/// classifier as a `StorageError`, or a read refused with that case would drop
/// the record. The Rust port maps the same reads to `SyncError::TransportFailure`
/// (`rust/src/federation/apply_record.rs`), so a read error keeps a held record queued in both ports.
///
/// The writes inside the applying transaction, side-table bookkeeping
/// included, are not wrapped: their refusal is the applying write's.
package enum InboundApplyRead {
    /// Runs `read` and returns its value; any error it throws is rethrown as
    /// `SyncError.transportFailure(detail: "read <table>: <error>")`. Runs on the
    /// caller's isolation, so an actor-isolated apply can pass a closure that
    /// is not `Sendable`.
    package static func run<T>(
        table: String,
        isolation: isolated (any Actor)? = #isolation,
        _ read: () async throws -> T
    ) async throws -> T {
        do {
            return try await read()
        } catch {
            throw SyncError.transportFailure(detail: "read \(table): \(error)")
        }
    }
}
