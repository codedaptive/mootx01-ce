// StorageMaintenance.swift
//
// Physical storage maintenance — WAL checkpoint + page reclamation.
//
// The shared-content 1.1 migration retires legacy tables through declared
// schema migrations, which moves their pages to the SQLite freelist but does
// NOT shrink the database file. This surface is the substrate-level primitive
// that returns those pages to the filesystem (P5: `completeSharedContentReclaim`
// runs it during a maintenance window), and the general-purpose maintenance
// hook for the admin plane.
//
// Exposed as a distinct protocol (not merged into Storage) following the
// StorageIntrospection precedent: the addition is purely additive, existing
// Storage conformers are not broken, and consumers probe capability with
// `as? StorageMaintenance`.
//
// Per-backend contract:
//
// | Behaviour                | SQLite            | PostgreSQL       | InMemory |
// |--------------------------|-------------------|------------------|----------|
// | estimatedReclaimableBytes| freelist×pageSize | 0                | 0        |
// |                          |  + WAL file bytes |                  |          |
// | performMaintenance       | checkpoint+VACUUM | no-op (server-   | no-op    |
// |                          |                   |  managed)        |          |
// | quiescence check         | rejects when a    | n/a              | n/a      |
// |                          |  txn is open      |                  |          |
// | disk-capacity check      | preflight against | n/a              | n/a      |
// |                          |  live-page bytes  |                  |          |

import Foundation

/// Physical maintenance capability. Probe with `storage as? StorageMaintenance`.
public protocol StorageMaintenance: Sendable {
    /// Estimate of the filesystem bytes `performMaintenance` would release:
    /// freelist pages × page size, plus the current WAL file size. Cheap
    /// (read-only PRAGMAs + one file stat); safe to poll for status surfaces.
    func estimatedReclaimableBytes() async throws -> Int64

    /// Run the maintenance pass (SQLite: WAL checkpoint + VACUUM).
    ///
    /// - Parameters:
    ///   - progress: Invoked at the start of each phase. Optional.
    ///   - shouldCancel: Polled at each phase boundary; returning true
    ///     aborts with `.cancelled(atPhase:)` BEFORE the next phase starts.
    ///     VACUUM itself is atomic and is never interrupted mid-flight.
    /// - Returns: The post-operation introspection report.
    /// - Throws: `StorageMaintenanceError`.
    func performMaintenance(
        progress: (@Sendable (StorageMaintenanceProgress) -> Void)?,
        shouldCancel: (@Sendable () -> Bool)?
    ) async throws -> StorageMaintenanceReport

    /// Detect and repair foreign SQLite geometry (nonzero reserved-bytes-per-page,
    /// file header byte 20 ≠ 0). Returns a no-op report when the estate is already
    /// at reserve=0 or is a Mode-3 encrypted estate (SQLCipher manages its own
    /// reserve). Must be called BEFORE any capsule that invokes `performMaintenance`
    /// — VACUUM fails on foreign geometry.
    func normalizeGeometry() async throws -> GeometryNormalizationReport
}
