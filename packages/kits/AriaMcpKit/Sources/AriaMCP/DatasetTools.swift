import AriaMCPWire

// DatasetTools.swift
// AriaMcpKit
//
// MCP tool surface for user-defined tabular datasets (spec §5).
//
// Three tools:
//   moot_file_dataset   — create a dataset handle plus backend table, bulk-load rows
//   moot_dataset_query  — predicate query over a dataset's rows
//   moot_dataset_stats  — per-column aggregate statistics passthrough
//
// Design decisions documented here so future agents do not re-derive them:
//
//   DISPATCH SHAPE: static enum with isDatasetTool(), plus one static direct
//   handler per tool: directFileDataset, directDatasetQuery,
//   directDatasetStats.
//
//   PROVENANCE: .interface — dataset tools are user-facing CRUD operations that
//   target a specific estate. Their schemas live in the v2 catalog
//   (AriaV2SelectedCatalog), not here.
//
//   CSV SIZE CAP: csvPathSizeCapBytes = 100 MiB. Rationale: generous for
//   substantial real-world datasets while bounding peak parse memory.
//   A 100 MiB CSV with 50 columns averages ~2 MiB/column value array at parse
//   time; peak memory during inline build is O(fileSize). Larger files should
//   be pre-split or streamed (v2 Parquet/streaming path).
//
//   PATH SECURITY: csv_path is canonicalized (resolving symlinks) to the REAL
//   path, checked to be a regular file, and confined to the import root
//   (home directory) by component-wise prefix match — a canonicalized path
//   outside the root is rejected (a prompt-injected client must not read
//   arbitrary files). Only the basename is written to the handle's
//   sourceDescription ("csv:<basename>"); the canonical path
//   goes to the server-side audit log only, never to the client-visible
//   handle field, so filesystem layout is not disclosed in tool responses.
//
//   TYPE INFERENCE: unhinted inline strings try Int64 → finite Double → text.
//   CSV infers each column from all nonempty cells, trying Int64 first, then
//   finite Double, else text. Empty CSV cells become null (TypedValue.null).
//
//   REJECTION SEMANTICS: an invalid column name fails the whole import with a
//   clear error before any DDL is emitted. There is no sanitize-and-continue
//   path. If handle creation fails after the table is created, the table is
//   dropped (atomic intent: either both succeed or neither persists).
//
//   WITHDRAWN HANDLE: moot_dataset_query and moot_dataset_stats call
//   resolveActiveDatasetHandle() which throws LocusKitError.withdrawnDatasetHandle
//   when the id has dataset handles but none is untombstoned and in a cluster-A
//   state (an id with no handle at all throws drawerNotFound instead).
//   Both tools map
//   this to a clear refusal rather than an opaque error.
//
//   FLOAT WIRE DISCIPLINE: query rows and stats keep Double (f64) values
//   as JSON numbers. Human-readable float text uses Swift's String(d),
//   including ".0" for whole values, with no Float32 intermediates.
//   Dataset text parity over the shared fixture range is checked by
//   dataset_value_text_parity.json; K-159 stays open for the ancient end of the
//   timestamp range.
//
//   LAYERED SIGNATURES: moot_file_dataset computes tier-1 (table)
//   and tier-2 (column) signatures AFTER the handle is captured — sample the
//   first datasetSignatureSampleSize rows, gather columnStats per column, and
//   call kit.computeDatasetSignatures, which patches the handle drawer's
//   reserved fields. Signature failure is NON-FATAL: the dataset and handle
//   are already committed, so the tool reports "signatures: pending" rather
//   than dropping a loaded table.

import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit

/// Namespace for the dataset tool surface. No instances.
enum DatasetTools {

    // MARK: - Constants

    /// Maximum CSV file size accepted by moot_file_dataset.
    ///
    /// 100 MiB (104,857,600 bytes). Rationale: generous for substantial real-world
    /// datasets while bounding peak parse memory. A 100 MiB CSV with 50 columns
    /// averages ~2 MiB/column value array during inline parse; peak memory is
    /// O(fileSize). Larger files should be pre-split or use a streaming import
    /// path (v2 Parquet).
    static let csvPathSizeCapBytes: Int64 = 100 * 1_048_576  // 100 MiB

    // MARK: - Tool name membership

    static let datasetToolNames: Set<String> = [
        "moot_file_dataset",
        "moot_dataset_query",
        "moot_dataset_stats",
    ]

    /// True when `name` is a dataset tool dispatched before the interface tier.
    static func isDatasetTool(_ name: String) -> Bool {
        datasetToolNames.contains(name)
    }
}
