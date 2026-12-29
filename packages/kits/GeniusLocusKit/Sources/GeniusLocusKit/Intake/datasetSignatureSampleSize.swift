// datasetSignatureSampleSize.swift
// GeniusLocusKit — Intake
//
// Layered dataset signatures (tier 1: table, tier 2: column).
//
// ## Architecture
//
// Two tiers of content fingerprint are computed and stored in the dataset
// handle's DatasetHandleContent JSON payload:
//
//   Tier 1 (table): One SHA-256 over the dataset schema (column names and
//   declared types, sorted ascending by name) concatenated with up to
//   `datasetSignatureSampleSize` (128) sampled rows in backend default order
//   (rowid asc for SQLite, insertion order for InMemory). Domain tag 0x10
//   distinguishes this preimage from Merkle node/leaf preimages (0x00–0x03).
//   Stored in DatasetHandleContent.tableSignature.
//
//   Tier 2 (column): One SHA-256 per column over (name, declared type,
//   value-distribution sketch). The sketch: distinct count, null count, min,
//   max from ColumnStats, plus the top-K (K=20, `datasetSignatureTopKCount`)
//   most-frequent values derived from `sampledRows`. Domain tag 0x11.
//   Stored in DatasetHandleContent.columnSignatures keyed by column name.
//
// ## Why SHA-256 / reuse rationale
//
// The existing codebase already uses SHA-256 (via SubstrateKernel.SHA256)
// for content-addressing audit log entries (cookbook §5.1). Inventing a
// second content-hash scheme for dataset signatures would add maintenance
// surface with no benefit. Domain tags (0x10/0x11) isolate these preimages
// from the Merkle scheme's (0x00–0x03) without requiring a separate primitive.
//
// ## No row fingerprints
//
// Individual row fingerprints are explicitly out of scope. The signature code
// does not read individual dataset rows directly; it operates on pre-fetched
// `sampledRows` passed by the tool layer, keeping query overhead
// under caller control.
//
// ## Dreaming / matrix safety
//
// The updated handle drawer flows into recall exactly like any other drawer.
// Updating the `content` JSON column does not feed the association matrix or
// trigger distillation / dreaming — the matrix tier reads adjective and
// operational bitmaps, not the JSON content blob.
//
// ## Call contract for the tool layer
//
// The tool layer (moot_file_dataset) calls:
//
//   let sampledRows = try await datasetStore.queryRows(
//       id: datasetId, predicate: nil, orderBy: [],
//       limit: datasetSignatureSampleSize, offset: nil, columns: nil
//   )
//   let statsByColumn = try await Dictionary(uniqueKeysWithValues:
//       columns.map { ($0.name, try await datasetStore.columnStats(id: datasetId, column: $0.name)) }
//   )
//   let updatedDrawer = try await kit.computeDatasetSignatures(
//       handle: handle, drawerId: drawerID, columns: columns,
//       columnStats: statsByColumn, sampledRows: sampledRows, now: now
//   )
//
// This file holds the sample-size constant; `datasetSignatureTopKCount.swift`
// holds the sketch size. The verb sits beside it
// in `GeniusLocusKit+computeDatasetSignatures.swift`, the preimage helpers in
// `DatasetSignatureComputer.swift` and its `DatasetSignatureComputer+<name>.swift`
// extensions.
import Foundation
import LocusKit
import PersistenceKit
import SubstrateKernel

// MARK: - Sampling and sketch constants

/// Maximum number of rows sampled when computing the table-level signature
/// (tier 1). Rows are taken in backend default order — rowid ascending for
/// SQLite, insertion order for InMemory. The fixed value keeps the sample
/// window identical on every platform.
///
/// The constant is `public` so the tool layer can pass it to
/// `DatasetStore.queryRows(limit:)` without hard-coding the number.
public let datasetSignatureSampleSize: Int = 128
