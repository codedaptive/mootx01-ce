// StorageMaintenanceReport.swift
//
// The report of a `StorageMaintenance` pass.

import Foundation

/// Post-operation introspection: what the maintenance pass found and freed.
///
/// `reclaimedBytes` is measured against the FILESYSTEM (database file + WAL
/// file before vs. after), not the logical page count — the exit contract of
/// the shared-content migration is that free pages are returned to the
/// filesystem, so the report proves exactly that.
public struct StorageMaintenanceReport: Sendable, Equatable, Codable {
    /// Backend discriminator: "sqlite", "postgresql", or "inmemory".
    public let backend: String
    /// True when a physical operation actually ran (SQLite). False for the
    /// explicit no-op backends (in-memory has no pages; PostgreSQL page
    /// reclamation is server-managed by autovacuum).
    public let performed: Bool
    /// Human-readable note for the no-op cases; nil when `performed`.
    public let note: String?
    public let pageSizeBytes: Int64
    public let pageCountBefore: Int64
    public let pageCountAfter: Int64
    public let freelistPagesBefore: Int64
    public let freelistPagesAfter: Int64
    /// Database file size on disk (bytes), before/after.
    public let fileSizeBytesBefore: Int64
    public let fileSizeBytesAfter: Int64
    /// WAL file size on disk (bytes), before/after. 0 when absent.
    public let walBytesBefore: Int64
    public let walBytesAfter: Int64
    /// Filesystem bytes released: (file+WAL before) − (file+WAL after),
    /// floored at 0.
    public let reclaimedBytes: Int64
    /// Wall-clock duration of the operation in seconds.
    public let durationSeconds: Double

    public init(
        backend: String, performed: Bool, note: String?,
        pageSizeBytes: Int64, pageCountBefore: Int64, pageCountAfter: Int64,
        freelistPagesBefore: Int64, freelistPagesAfter: Int64,
        fileSizeBytesBefore: Int64, fileSizeBytesAfter: Int64,
        walBytesBefore: Int64, walBytesAfter: Int64,
        reclaimedBytes: Int64, durationSeconds: Double
    ) {
        self.backend = backend
        self.performed = performed
        self.note = note
        self.pageSizeBytes = pageSizeBytes
        self.pageCountBefore = pageCountBefore
        self.pageCountAfter = pageCountAfter
        self.freelistPagesBefore = freelistPagesBefore
        self.freelistPagesAfter = freelistPagesAfter
        self.fileSizeBytesBefore = fileSizeBytesBefore
        self.fileSizeBytesAfter = fileSizeBytesAfter
        self.walBytesBefore = walBytesBefore
        self.walBytesAfter = walBytesAfter
        self.reclaimedBytes = reclaimedBytes
        self.durationSeconds = durationSeconds
    }

    /// The canonical no-op report for backends with nothing to reclaim.
    public static func noOp(backend: String, note: String) -> StorageMaintenanceReport {
        StorageMaintenanceReport(
            backend: backend, performed: false, note: note,
            pageSizeBytes: 0, pageCountBefore: 0, pageCountAfter: 0,
            freelistPagesBefore: 0, freelistPagesAfter: 0,
            fileSizeBytesBefore: 0, fileSizeBytesAfter: 0,
            walBytesBefore: 0, walBytesAfter: 0,
            reclaimedBytes: 0, durationSeconds: 0)
    }
}
