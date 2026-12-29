import Foundation
import LocusKit
import PersistenceKit
import SubstrateKernel

// MARK: - GeniusLocusKit extension

public extension GeniusLocusKit {

    /// Compute and persist layered signatures for a dataset handle.
    ///
    /// Derives and stores two tiers of content fingerprint in the handle's
    /// `DatasetHandleContent` JSON payload. See the `datasetSignatureSampleSize.swift`
    /// header for the full architecture description.
    ///
    /// - Parameters:
    ///   - handle: Estate handle identifying the estate that owns the drawer.
    ///   - drawerId: Row id of the dataset handle drawer (`Drawer.id`).
    ///   - columns: Column schema summaries at handle-creation time. These are
    ///     the columns whose names and declared types enter the preimage. Columns
    ///     are sorted by name ascending inside the preimage computation — the
    ///     caller need not pre-sort.
    ///   - columnStats: Per-column aggregate statistics keyed by column name
    ///     (from `DatasetStore.columnStats`). Missing entries default to all-zero
    ///     stats (count=0, distinctCount=0, nullCount=0, min=null, max=null).
    ///   - sampledRows: Up to `datasetSignatureSampleSize` rows fetched from
    ///     the dataset table in backend default order (from
    ///     `DatasetStore.queryRows(limit: datasetSignatureSampleSize)`). The
    ///     exact row count is encoded in the preimage so an empty or partial
    ///     sample still produces a valid, deterministic signature.
    ///   - now: Caller-supplied timestamp (deterministic-engine rule — callers
    ///     must not call `Date()` inside engine or store methods).
    /// - Returns: The updated `Drawer` read back from storage, with
    ///   `tableSignature` and `columnSignatures` populated in its content JSON.
    /// - Throws: `LocusKitError.drawerNotFound` when `drawerId` does not exist.
    ///   `LocusKitError.invalidContent` when the stored content JSON is malformed.
    ///   `GeniusLocusKitError.estateNotOpen` when `handle` is stale.
    func computeDatasetSignatures(
        handle: EstateHandle,
        drawerId: String,
        columns: [DatasetColumnSummary],
        columnStats: [String: ColumnStats],
        sampledRows: [StorageRow],
        now: Date
    ) async throws -> Drawer {
        try requireMounted(handle, verb: "computeDatasetSignatures")
        let estate = try estate(for: handle)

        // --- Tier 1: table signature ---
        //
        // Preimage: domain tag 0x10 + column schema (sorted by name asc) +
        // sample row count + each sampled row's key-value pairs (keys sorted).
        // See DatasetSignatureComputer.tableSignaturePreimage for full detail.
        let tablePreimage = DatasetSignatureComputer.tableSignaturePreimage(
            columns: columns,
            sampledRows: sampledRows
        )
        let tableSigBytes = SHA256.hash(tablePreimage)
        let tableSignature = tableSigBytes.map { String(format: "%02x", $0) }.joined()

        // --- Tier 2: per-column signatures ---
        //
        // Preimage: domain tag 0x11 + column name + declared type + stats fields
        // (count, distinctCount, nullCount, min, max) + top-K most-frequent
        // values from sampledRows (sorted by canonical bytes asc for determinism).
        // Top-K is derived from sampledRows, not a separate query.
        var colSignatures: [String: String] = [:]
        for col in columns {
            // Default to all-zero stats when the caller omits a column entry.
            let stats = columnStats[col.name] ?? ColumnStats(
                count: 0, distinctCount: 0, nullCount: 0,
                min: .null, max: .null
            )
            let topK = DatasetSignatureComputer.computeTopK(
                columnName: col.name,
                sampledRows: sampledRows,
                k: datasetSignatureTopKCount
            )
            let colPreimage = DatasetSignatureComputer.columnSignaturePreimage(
                name: col.name,
                dataType: col.dataType,
                stats: stats,
                topKValues: topK
            )
            let colSigBytes = SHA256.hash(colPreimage)
            colSignatures[col.name] = colSigBytes.map { String(format: "%02x", $0) }.joined()
        }

        return try await estate.patchDatasetHandleSignatures(
            rowID: drawerId,
            tableSignature: tableSignature,
            columnSignatures: colSignatures,
            now: now
        )
    }
}
