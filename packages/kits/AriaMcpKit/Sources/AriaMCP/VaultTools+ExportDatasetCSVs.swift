// VaultTools+ExportDatasetCSVs.swift: companion CSV export for dataset handle notes.

import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit

extension VaultTools {

    /// Maximum rows exported per dataset companion CSV.
    private static let datasetExportRowCap = 1_000_000

    /// Render a TypedValue as a CSV cell string for companion CSV export.
    ///
    /// Null → empty string (the import side reads empty → null, matching
    /// the moot_file_dataset CSV path). Float → Swift's `String(d)` which is
    /// the shortest-roundtrip f64 representation, including ".0" for whole values.
    /// UUIDs use lowercase text; timestamps use whole-second ISO-8601 with Z.
    /// Opaque values use empty fields. Never Float32.
    /// Cell spellings across the shared fixture range are checked by
    /// dataset_value_text_parity.json; K-159 stays open for the ancient end of the
    /// timestamp range.
    private static func typedValueToCSVText(_ v: TypedValue) -> String {
        switch v {
        case .null:          return ""
        case .bool(let b):   return b ? "true" : "false"
        case .int(let i):    return "\(i)"
        case .bitmap(let i): return "\(i)"
        // f64 shortest roundtrip.
        case .float(let d):  return String(d)
        case .text(let s):   return s
        case .uuid(let u):   return u.uuidString.lowercased()
        // BUG K-159: at the ancient end of the range Foundation's ISO8601DateFormatter
        // prints -62135596800000 ms as `0001-01-03T00:00:00Z` while the Rust port prints
        // `0001-01-01T00:00:00Z`; the cause is not yet ruled.
        case .timestamp(let date): return ISO8601DateFormatter().string(from: date)
        default:             return ""
        }
    }

    /// Export companion CSV files alongside dataset handle notes in the vault.
    ///
/// Called as a post-step in `launchExport` after `bridge.export` and the
    /// manifest merge (`VaultExportManifest.merge`) complete. For each note
    /// with `contentKind: 7`, queries the DatasetStore and writes a
    /// companion `<slug>.csv` next to the `.md`.
    ///
    /// ## Sensitivity gate
    ///
    /// Handles with `sensitivity: restricted` or `sensitivity: secret` in their
    /// frontmatter have their note exported (by `bridge.export`) but NO companion
    /// CSV written. This prevents bulk CSV data from leaving the estate unprotected
    /// alongside a sensitive handle note. A logged notice and a warning entry are
    /// emitted for each skipped handle.
    ///
    /// Non-fatal: individual failures are collected as warnings and returned.
    /// Returns `(csvCount, warnings)`.
    static func exportDatasetCSVs(
        vaultURL: URL, kit: GeniusLocusKit, handle: EstateHandle
    ) async -> (count: Int, warnings: [String]) {
        let datasetNotes = scanDatasetNotes(vaultURL: vaultURL)
        guard !datasetNotes.isEmpty else { return (0, []) }

        let datasetStore: any DatasetStore
        do {
            datasetStore = try await kit.datasetStore(for: handle)
        } catch {
            return (0, ["vault_export: no DatasetStore; dataset CSVs skipped: \(error.localizedDescription)"])
        }

        var count = 0
        var warnings: [String] = []

        for note in datasetNotes {
            // Sensitivity gate — skip CSV for restricted/secret dataset handles.
            //
            // The .md handle note is already in the vault (written by bridge.export,
            // which applies the bulk-channel tier rules). This gate prevents companion
            // CSV data from riding alongside a sensitive handle note.
            //
            // Behaviour:
            //   - normal / elevated:   note exported AND csv exported (no change)
            //   - restricted / secret: note exported, CSV is SKIPPED with a logged notice
            //
            // "restricted" and "secret" map to sensitivity tiers excluded from
            // bulk data export. Their CSV content must not leave the estate unprotected.
            let noteSensitivity = vaultSensitivityToAdjectiveSensitivity(
                from: note.frontmatter["sensitivity"])
            if noteSensitivity == .restricted || noteSensitivity == .secret {
                let logLine = VaultExportSensitiveSkipLogLine(
                    notePath: note.path, frontmatterSensitivity: note.frontmatter["sensitivity"])
                logLine.writeToUnifiedLog()
                warnings.append(
                    "vault_export: \(note.path): sensitivity=\(logLine.publicSensitivity) — " +
                    "CSV skipped (handle note exported; dataset CSV withheld)")
                continue
            }

            // Decode DatasetHandleContent from the note body to get the dataset UUID.
            let handleContent: DatasetHandleContent
            do {
                handleContent = try DatasetHandleContent.decode(from: note.body)
            } catch {
                warnings.append("vault_export: \(note.path): cannot decode DatasetHandleContent; skipped")
                continue
            }

            let datasetId = handleContent.datasetId

            // Query rows (capped at datasetExportRowCap to bound file size).
            let rows: [StorageRow]
            do {
                rows = try await datasetStore.queryRows(
                    id: datasetId, predicate: nil, orderBy: [],
                    limit: datasetExportRowCap, offset: nil, columns: nil)
            } catch {
                warnings.append("vault_export: \(note.path): queryRows failed (\(error.localizedDescription)); skipped")
                continue
            }

            // Build CSV: header row (column names only), then one data row per StorageRow.
            let colNames = handleContent.columns.map(\.name)
            var csvLines: [String] = []
            // Header: just column names, RFC-4180 escaped.
            csvLines.append(colNames.map { escapeCSVField($0) }.joined(separator: ","))
            // Data rows: column order matches header.
            for row in rows {
                let cells = colNames.map { col in
                    escapeCSVField(typedValueToCSVText(row.values[col] ?? .null))
                }
                csvLines.append(cells.joined(separator: ","))
            }
            let csvContent = csvLines.joined(separator: "\n")

            // Companion CSV path: replace `.md` with `.csv` (e.g. Wing/Room/Slug.csv).
            let noteURL = vaultURL.appendingPathComponent(note.path)
            let csvURL = noteURL.deletingPathExtension().appendingPathExtension("csv")

            do {
                try csvContent.write(to: csvURL, atomically: true, encoding: .utf8)
                count += 1
            } catch {
                let csvPath = VaultTools.relativePath(of: csvURL, under: vaultURL)
                warnings.append("vault_export: failed to write \(csvPath) (\(error.localizedDescription))")
            }
        }

        return (count, warnings)
    }
}
