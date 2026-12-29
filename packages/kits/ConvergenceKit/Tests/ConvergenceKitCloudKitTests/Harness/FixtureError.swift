// FixtureError.swift
//
// Errors TwoEstateFixture throws or describes for write-wait and convergence failures.

/// Sendable errors describing fixture write-wait and convergence failures.
public enum FixtureError: Error, Sendable, Equatable {
    /// `writeLocal` timed out (30 s) waiting for a new outbox entry for the written table.
    case outboxTimeoutAfterWrite(table: String)
    /// A convergence mismatch description; `assertSyncMetaMatch` records test issues instead.
    case convergenceMismatch(detail: String)
}
