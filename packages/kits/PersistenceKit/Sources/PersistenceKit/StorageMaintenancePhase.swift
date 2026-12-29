// StorageMaintenancePhase.swift
//
// The phases of a `StorageMaintenance` pass.

import Foundation

/// The maintenance operation's phases, in execution order.
public enum StorageMaintenancePhase: String, Sendable, Codable, CaseIterable {
    /// Quiescence and disk-capacity verification; before/after baselines.
    case preflight
    /// `PRAGMA wal_checkpoint(TRUNCATE)` — flush and truncate the WAL.
    case walCheckpoint
    /// `VACUUM` — rewrite the database, returning freelist pages to the
    /// filesystem. Atomic at the SQLite level: cancellation is honoured
    /// BETWEEN phases, never mid-VACUUM.
    case vacuum
    /// Post-operation introspection (page counts, file sizes, report).
    case introspection
}
