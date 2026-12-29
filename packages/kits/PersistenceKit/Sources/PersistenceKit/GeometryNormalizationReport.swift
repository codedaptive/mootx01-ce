// GeometryNormalizationReport.swift
//
// The report of `StorageMaintenance.normalizeGeometry()`.

import Foundation

/// Outcome of the geometry-normalization surface operation.
///
/// Geometry normalization detects and corrects a nonzero SQLite per-page
/// reserved-bytes field (file header byte 20). Apple's SEE-provisioned
/// `/usr/bin/sqlite3` reserves 12 bytes per page for per-page IVs. On a
/// plaintext estate this triggers SQLCipher's `attachFunc` heuristic, which
/// calls `sqlcipherCodecAttach(nKey=0)` for any keyless ATTACH and fails with
/// "unable to open database" — blocking VACUUM. The repair exports the estate
/// content through the empty-key ATTACH escape hatch (`KEY ''`) to a fresh
/// plaintext sibling and atomically renames it over the original. Encrypted
/// estates (Mode 3 / fullDatabase) are skipped: their reserve bytes belong to
/// SQLCipher's own per-page authentication layer.
public struct GeometryNormalizationReport: Sendable, Equatable, Codable {
    /// True when the normalization swap ran (reserve was nonzero and the
    /// estate is plaintext). False for pass-through cases (reserve=0,
    /// encrypted, non-SQLite backends).
    public let normalized: Bool
    /// The reserve value found before normalization; 0 when no work was done.
    public let reserveBytesBefore: Int
    /// Wall-clock duration of the operation in seconds; 0 for no-ops.
    public let durationSeconds: Double

    public init(normalized: Bool, reserveBytesBefore: Int, durationSeconds: Double) {
        self.normalized = normalized
        self.reserveBytesBefore = reserveBytesBefore
        self.durationSeconds = durationSeconds
    }

    /// No-op report for plaintext estates already at reserve=0, encrypted
    /// estates, and backends that do not implement this operation.
    public static func noOp(reserveBytesBefore: Int = 0) -> GeometryNormalizationReport {
        GeometryNormalizationReport(
            normalized: false, reserveBytesBefore: reserveBytesBefore, durationSeconds: 0)
    }
}
