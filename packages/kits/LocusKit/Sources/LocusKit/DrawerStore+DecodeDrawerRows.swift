// DrawerStore+DecodeDrawerRows.swift
//
// Decoding drawer rows: strict, resilient, and skipping corrupt rows.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// Decode drawer rows from storage.
    func decodeDrawerRows(
        _ rows: [StorageRow]
    ) throws -> [Drawer] {
        try rows.map { try Self.drawerFromRow($0) }
    }

    /// Decode drawer rows with skip-corrupt resilience.
    func decodeDrawerRowsResilient(
        _ rows: [StorageRow],
        scan: String
    ) throws -> [Drawer] {
        try Self.decodeDrawerRowsSkipCorrupt(rows, scan: scan)
    }

    /// Decode a slice of `StorageRow` values into `Drawer` values, skipping
    /// rows that fail with `LocusKitError.corruptStoredValue`.
    ///
    /// ## Scan-level resilience
    ///
    /// The per-value strict decode in `drawerFromRow` and in PersistenceKit's
    /// SQLite backend (fail-loud, no silent identity lie) is preserved for POINT
    /// LOOKUPS. For CORPUS SCANS (`allDrawers`, `drawersIn(wing:)`, etc.) one
    /// corrupt row must NOT brick the entire estate. This helper implements the
    /// skip-and-log policy:
    ///
    ///   - `.corruptStoredValue` from `drawerFromRow` (e.g. a non-parseable
    ///     `lineageID` UUID) → log a warning via OSLog, skip the row, continue.
    ///   - Any other error (storage backend failure, SQL engine error) →
    ///     re-throw immediately. These indicate a systemic failure, not a data
    ///     problem, and the caller must surface them.
    ///
    /// Timestamp corruption (a `+58432-…` value in `filedAt`) is caught one
    /// level earlier by PersistenceKit's `readColumn` which returns a
    /// `.corruptStoredValue` `StorageError`; that error propagates through
    /// `query()` and surfaces as a throw before this function is called. When
    /// the upstream `query()` call itself throws `.corruptStoredValue`, the
    /// corpus-scan callers catch it and return an empty result plus a log. This
    /// function handles only decode failures that `drawerFromRow` surfaces after
    /// a clean `query()`.
    static func decodeDrawerRowsSkipCorrupt(
        _ rows: [StorageRow],
        scan: String
    ) throws -> [Drawer] {
        var out = [Drawer]()
        out.reserveCapacity(rows.count)
        for row in rows {
            do {
                out.append(try drawerFromRow(row))
            } catch LocusKitError.corruptStoredValue(let table, let column, let storedText) {
                drawerStoreLog.warning(
                    "[\(scan, privacy: .public)] Skipping corrupt drawer row (table='\(table, privacy: .public)' column='\(column, privacy: .public)' storedText='\(storedText, privacy: .public)'). The row will not appear in corpus scans until repaired."
                )
                // Continue — skip this row, collect the rest.
            } catch {
                throw error // systemic failure — re-throw
            }
        }
        return out
    }
}
