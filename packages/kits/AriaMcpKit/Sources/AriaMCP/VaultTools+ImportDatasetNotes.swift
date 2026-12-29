// VaultTools+ImportDatasetNotes.swift
// Dataset handle note import through GLK's governed filing path.
//
// One function body of about 180 lines; splitting it would change its logic, so this
// file stays over the 150-line limit.

import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit

extension VaultTools {

    /// Vault CSV companion size cap (100 MiB).
    private static let vaultCSVSizeCapBytes: Int64 = 100 * 1_048_576

    /// Import dataset handle notes through GLK's governed filing path (bypasses DrawerMapping).
    ///
    /// For each `VaultDatasetNoteRecord` with `contentKind: 7`:
    ///   1. Decode `DatasetHandleContent` from note body.
    ///   2. Validate column identifiers before DDL.
    ///   3. Read companion `.csv` at same path with `.csv` extension.
    ///   4. Parse CSV; check size cap.
    ///   5. `fileDataset` coordinates `createDataset` → `appendRows` → typed handle capture.
    ///   6. Compute signatures non-fatally.
    ///
    /// Returns `(importedCount, warnings)`.
    static func importDatasetNotes(
        vaultURL: URL,
        datasetNotes: [VaultDatasetNoteRecord],
        kit: GeniusLocusKit,
        handle: EstateHandle,
        now: Date
    ) async -> (imported: Int, warnings: [String]) {
        guard !datasetNotes.isEmpty else { return (0, []) }

        let datasetStore: any DatasetStore
        do {
            datasetStore = try await kit.datasetStore(for: handle)
        } catch {
            return (0, ["vault_import: no DatasetStore; dataset notes skipped: \(error.localizedDescription)"])
        }

        var imported = 0
        var warnings: [String] = []

        for note in datasetNotes {
            // 1. Decode DatasetHandleContent from the note body.
            let handleContent: DatasetHandleContent
            do {
                handleContent = try DatasetHandleContent.decode(from: note.body)
            } catch {
                warnings.append("vault_import: \(note.path): cannot decode DatasetHandleContent; skipped")
                continue
            }

            let datasetId = handleContent.datasetId

            // 2. Validate column identifiers BEFORE any DDL.
            var validationFailed = false
            for col in handleContent.columns {
                do {
                    try validateSQLIdentifier(col.name)
                } catch {
                    warnings.append("vault_import: \(note.path): invalid column identifier \"\(col.name)\"; skipped")
                    validationFailed = true
                    break
                }
            }
            if validationFailed { continue }

            // 3. Build column declarations from handle content (types preserved from original).
            let columnDecls = handleContent.columns.map { col in
                ColumnDeclaration(name: col.name, type: columnTypeFromLabel(col.dataType))
            }
            let schema = DatasetSchema(columns: columnDecls, primaryKeyColumn: nil)

            // 4. Locate and read companion CSV.
            // Companion path: replace `.md` with `.csv`.
            let noteURL = vaultURL.appendingPathComponent(note.path)
            let csvURL = noteURL.deletingPathExtension().appendingPathExtension("csv")
            let csvRelPath = VaultTools.relativePath(of: csvURL, under: vaultURL)

            let fm = FileManager.default
            guard fm.fileExists(atPath: csvURL.path) else {
                // No companion CSV — log warning but skip this note.
                // (Handle was exported without a backing table, or CSV was deleted.)
                warnings.append("vault_import: \(note.path): no companion CSV at \(csvRelPath); skipped")
                continue
            }

            let attrs = try? fm.attributesOfItem(atPath: csvURL.path)
            let csvSize = (attrs?[.size] as? Int64) ?? Int64((attrs?[.size] as? Int) ?? 0)
            if csvSize > vaultCSVSizeCapBytes {
                let capMiB = vaultCSVSizeCapBytes / 1_048_576
                let fileMiB = Double(csvSize) / 1_048_576.0
                warnings.append(
                    "vault_import: \(csvRelPath) exceeds \(capMiB) MiB size cap " +
                    "(\(String(format: "%.1f", fileMiB)) MiB); skipped")
                continue
            }

            guard let csvData = try? Data(contentsOf: csvURL),
                  let csvContent = String(data: csvData, encoding: .utf8) else {
                warnings.append("vault_import: \(note.path): cannot read companion CSV; skipped")
                continue
            }

            // 5. Parse CSV.
            let csvLines = vaultSplitCSVLines(csvContent)
            guard !csvLines.isEmpty else {
                warnings.append("vault_import: \(csvRelPath) is empty; skipped")
                continue
            }

            // Header line provides column-name → field-index mapping.
            let headerFields = vaultParseCSVRecord(csvLines[0])
            var colIndex: [String: Int] = [:]
            for (i, h) in headerFields.enumerated() { colIndex[h] = i }

            let colTypes: [(name: String, type: ColumnType)] = handleContent.columns.map { col in
                (col.name, columnTypeFromLabel(col.dataType))
            }

            var typedRows: [[String: TypedValue]] = []
            typedRows.reserveCapacity(max(0, csvLines.count - 1))
            for line in csvLines.dropFirst() {
                let fields = vaultParseCSVRecord(line)
                var row: [String: TypedValue] = [:]
                for (colName, colType) in colTypes {
                    let cell: String? = colIndex[colName].flatMap { i in
                        i < fields.count && !fields[i].isEmpty ? fields[i] : nil
                    }
                    row[colName] = vaultParseTypedValue(cell, as: colType)
                }
                typedRows.append(row)
            }

            // 6. File backend table and typed handle through GLK. Source
            // description stays faithful to the original handle for audit.
            let sensitivity = vaultSensitivityToAdjectiveSensitivity(
                from: note.frontmatter["sensitivity"])
            let udc = note.frontmatter["udc"].flatMap { $0.isEmpty ? nil : $0 } ?? "000"
            let room = note.frontmatter["room"].flatMap { $0.isEmpty ? nil : $0 } ?? "Datasets"
            let columnSummaries = handleContent.columns.map { col in
                DatasetColumnSummary(name: col.name, dataType: col.dataType)
            }

            let drawer: Drawer
            do {
                drawer = try await kit.fileDataset(handle, DatasetFilingFrame(
                    datasetID: datasetId,
                    schema: schema,
                    rows: typedRows,
                    columns: columnSummaries,
                    sourceDescription: handleContent.sourceDescription,
                    wing: note.frontmatter["wing"].flatMap { $0.isEmpty ? nil : $0 },
                    room: room,
                    addedBy: "aria-mcp-vault-import",
                    sensitivity: sensitivity,
                    udcCode: udc), now: now)
            } catch {
                if let filing = error as? DatasetFilingError {
                    switch filing {
                    case .storageUnavailable:
                        warnings.append("vault_import: \(note.path): no DatasetStore; skipped")
                    case .createFailed:
                        warnings.append("vault_import: \(note.path): createDataset failed (\(error.localizedDescription)); skipped")
                    case .appendFailed:
                        warnings.append("vault_import: \(note.path): appendRows failed (\(error.localizedDescription)); table dropped")
                    case .handleFailed:
                        warnings.append("vault_import: \(note.path): captureDatasetHandle failed (\(error.localizedDescription)); table dropped")
                    }
                } else {
                    warnings.append("vault_import: \(note.path): captureDatasetHandle failed (\(error.localizedDescription)); table dropped")
                }
                continue
            }

            // 7. Signatures — non-fatal.
            // The dataset and handle are already committed; signature failure is recoverable.
            do {
                let sampledRows = try await datasetStore.queryRows(
                    id: datasetId, predicate: nil, orderBy: [],
                    limit: datasetSignatureSampleSize, offset: nil, columns: nil)
                var stats: [String: ColumnStats] = [:]
                for col in schema.columns {
                    stats[col.name] = try await datasetStore.columnStats(
                        id: datasetId, column: col.name)
                }
                _ = try await kit.computeDatasetSignatures(
                    handle: handle,
                    drawerId: drawer.id,
                    columns: columnSummaries,
                    columnStats: stats,
                    sampledRows: sampledRows,
                    now: now)
            } catch {
                warnings.append("vault_import: \(note.path): signatures pending (\(error.localizedDescription))")
            }

            imported += 1
        }

        return (imported, warnings)
    }
}
