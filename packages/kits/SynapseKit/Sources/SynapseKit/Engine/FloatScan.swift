// FloatScan.swift
//
// Float table scan: the pieces that let `VectorStore` rank a model's float
// rows page by page, straight from payload bytes, without decoding any row
// into a vector.
//
// The diskBacked float lane (and the fallback after an admission refusal)
// has no resident index, so every `findNearestFloat` / `findFarthestFloat`
// reads the model's serving-generation rows from the `vectors` table. The
// parts of that scan that need no storage are this file (the page constants)
// and one sibling file per piece, named after it (`floatScanPageRows.swift`,
// `planFloatScanPage.swift`, ...):
//
//   - `floatScanPageRows`: how many rows one page holds, from a byte budget,
//     so peak memory is a page, not the table.
//   - `planFloatScanPage`: the keyset-paging rule that never splits one
//     item's rows across two pages.
//   - `floatScanDistance`: the three metrics computed directly from the
//     little-endian f32 payload bytes (no `[Float]` per candidate).
//   - `FloatScanTopK`: the bounded top-k that retains `k` entries and
//     allocates only to grow, never per candidate.
//   - `offerFloatScanRow`: one storage row scored and offered to the top-k.
//   - `scanUnderStableServingGeneration`: the retry that keeps a paged scan
//     from mixing generations when a publish flip lands mid-scan.
//
// The order the list returns is the resident float index's (SPEC B-13):
// distance, then vecHash (FNV-1a 64 of the payload bytes), then itemID, then
// vectorIndex. modelID is fixed by the scan, and the UNIQUE constraint
// (item_id, vector_index, model_id, generation) makes (itemID, vectorIndex)
// unique inside one model and generation, so no further key part can decide
// an order.
//
// The Rust twin is rust/src/engine/float_scan.rs; the constants, the page
// rule and the arithmetic agree with it.

import Foundation
import PersistenceKit

/// Bytes of payload one page of the scan may hold. A page is the only slice
/// of the table held in memory at any moment, so this bounds the scan's peak
/// memory. Measured on 10,000 vectors of 128 floats: a 256 KiB page and a
/// 1 MiB page scan in the same time, and the smaller page holds a quarter of
/// the heap, so the smaller budget is the one kept.
internal let kFloatScanPageBudgetBytes = 256 * 1024

/// Bytes charged per row on top of the vector payload: the storage layer
/// hands each row back as a column map holding the item id, the vector index
/// and the payload, and that bookkeeping is a few hundred bytes. The charge
/// only has to keep the page near its budget; it is not a measurement.
internal let kFloatScanRowOverheadBytes = 512

/// Fewest rows a page may hold. Keeps very wide vectors from degrading to
/// one query per row.
internal let kFloatScanMinPageRows = 32

/// Most rows a page may hold. Keeps very narrow vectors from building a page
/// whose row bookkeeping alone is large.
internal let kFloatScanMaxPageRows = 4096

/// Columns the scan reads from the `vectors` table: the key parts that decide
/// order and the payload it scores. Nothing else crosses the storage layer.
internal let kFloatScanColumns = ["item_id", "vector_index", "payload"]

/// Times a scan is attempted when the serving generation moves under it (see
/// `scanUnderStableServingGeneration`). A flip is rare and quick, so a scan
/// that loses the race this many times in a row is reported, not retried
/// forever.
internal let kFloatScanGenerationAttempts = 3
