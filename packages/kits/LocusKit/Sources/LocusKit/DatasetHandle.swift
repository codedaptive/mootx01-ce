// DatasetHandle.swift
// LocusKit
//
// Dataset handle as first-class drawer.
//
// The handle is an ordinary drawer with contentKind == .dataset.
// Its content field stores DatasetHandleContent JSON.
// The creation seam (captureDatasetHandle) is the ONLY authorised
// path — the FDC classifier (moot_n_fdc / runReclassifyFDC) is barred
// from emitting contentKind .dataset; dataset handles are always skipped
// during reclassification.
//
// Sensitivity floor invariant: rows appended to the backing dataset table
// are expected to carry sensitivity at or below the handle drawer's
// sensitivity tier. This is an operator convention; the handle layer does not
// check row sensitivity.
//
// This file holds the handle's JSON payload, `DatasetHandleContent`. The
// Estate verbs are in Estate+captureDatasetHandle.swift,
// Estate+patchDatasetHandleSignatures.swift, Estate+DatasetHandleLookup.swift
// and Estate+DatasetEraseCascade.swift; `DatasetColumnSummary`,
// `datasetHandleEmbeddingModelID` and `importEmbeddingModelID` each have
// their own file.

import Foundation
import SubstrateTypes
import SubstrateKernel
import SubstrateLib

// MARK: - DatasetHandleContent

/// JSON payload stored in `Drawer.content` for drawers with
/// `contentKind == .dataset`.
///
/// Serialised as camelCase JSON. Foundation's `JSONEncoder` and
/// `JSONDecoder` use camelCase struct property names by default, so no
/// custom key strategy is required.
///
/// `tableSignature` and `columnSignatures` are optional fields in this JSON
/// payload. `captureDatasetHandle` writes them as nil; they stay nil until
/// `patchDatasetHandleSignatures` sets them.
public struct DatasetHandleContent: Codable, Sendable, Equatable {

    /// UUID of the backing dataset table in the `DatasetStore`.
    /// Used by the erase cascade in `GeniusLocusKit.expunge` to call
    /// `DatasetStore.dropDataset(id:)` when the handle is erased.
    public let datasetId: UUID

    /// Column schema summary at handle-creation time. Informational —
    /// the authoritative schema lives in the `DatasetStore` itself.
    public let columns: [DatasetColumnSummary]

    /// Row count at handle-creation time. Informational; may drift as
    /// rows are appended via `DatasetStore.appendRows`.
    public let rowCount: Int

    /// Human-readable description of the dataset's origin (e.g. CSV
    /// filename, API endpoint, tool invocation summary).
    public let sourceDescription: String

    // MARK: signature fields

    /// Dataset-level signature string. Set by `patchDatasetHandleSignatures`;
    /// nil until that call runs, including on a freshly captured handle.
    public let tableSignature: String?

    /// Per-column content signatures keyed by column name. Set by
    /// `patchDatasetHandleSignatures`; nil until that call runs, including on a
    /// freshly captured handle.
    public let columnSignatures: [String: String]?

    public init(
        datasetId: UUID,
        columns: [DatasetColumnSummary],
        rowCount: Int,
        sourceDescription: String,
        tableSignature: String? = nil,
        columnSignatures: [String: String]? = nil
    ) {
        self.datasetId = datasetId
        self.columns = columns
        self.rowCount = rowCount
        self.sourceDescription = sourceDescription
        self.tableSignature = tableSignature
        self.columnSignatures = columnSignatures
    }

    // MARK: - JSON round-trip

    /// Encode to a JSON string for storage in `Drawer.content`.
    ///
    /// Throws `LocusKitError.invalidContent` when JSON encoding fails or
    /// the output is not valid UTF-8 (both are programmer errors in
    /// practice; documented here for completeness).
    public func encode() throws -> String {
        let data = try JSONEncoder().encode(self)
        guard let string = String(data: data, encoding: .utf8) else {
            throw LocusKitError.invalidContent(
                "DatasetHandleContent: JSON encoding produced non-UTF-8 output"
            )
        }
        return string
    }

    /// Decode from the JSON string stored in `Drawer.content`.
    ///
    /// Throws `LocusKitError.invalidContent` when the string is not valid
    /// UTF-8 or when JSON decoding fails, embedding the underlying error
    /// message so callers can log the cause without re-wrapping.
    public static func decode(from json: String) throws -> DatasetHandleContent {
        guard let data = json.data(using: .utf8) else {
            throw LocusKitError.invalidContent(
                "DatasetHandleContent: content is not valid UTF-8"
            )
        }
        do {
            return try JSONDecoder().decode(DatasetHandleContent.self, from: data)
        } catch {
            throw LocusKitError.invalidContent(
                "DatasetHandleContent: JSON decode failed: \(error)"
            )
        }
    }
}
