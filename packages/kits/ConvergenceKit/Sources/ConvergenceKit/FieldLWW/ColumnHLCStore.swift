// ColumnHLCStore.swift
//
// Stateless CRUD namespace for the `_*_sync_meta_cols` per-column HLC side
// tables used by the `fieldLevelLWW` conflict policy.
//
// SCHEMA (v10, full-width column HLC storage, one 16-byte encoding for every
// HLC carrier):
//   table_name    TEXT NOT NULL — application table name
//   primary_key   TEXT NOT NULL — row UUID as TEXT
//   column_name   TEXT NOT NULL — application column name
//   col_hlc_wire  BLOB NULL     — HLC.wireBytes(hlc) / Rust wire_bytes(): 16 bytes
//                                 8 bytes physicalTime LE + 4 bytes logicalCount LE +
//                                 4 bytes nodeID LE. No bit-packing, so no
//                                 truncation at any physicalTime magnitude.
//                                 NULL for rows written before the v10 migration.
//   col_hlc       INT  NOT NULL — LEGACY. Kept for additive-migration safety
//                                 (CKSideSchema+Declaration.swift). Not read, and not written:
//                                 the SQL DEFAULT of 0 applies (see writeAll).
//   PRIMARY KEY (table_name, primary_key, column_name)
//
// WHY col_hlc_wire, not the packed col_hlc:
// HLC.packed keeps physicalTime in 40 bits (HLC.swift). Wall-clock physicalTime
// (ms since the Unix epoch) has exceeded 2^40 since about 2004, so a packed
// column HLC is truncated to a much smaller number. FieldLWWMerge.merge compares
// it against the lossless wire value, and the incoming HLC then wins every
// comparison whatever the true HLC order. Column HLCs therefore persist as
// HLC.wireBytes. Every HLC carrier persists the same encoding (side-schema v10),
// so the row-grain tombstone HLC and the column HLCs compare at the same width.
//
// WHY one row per column (not a JSON blob in one row):
// Per-column rows enable point reads and partial upserts without
// deserialising the entire map. For a table with 50 columns and 10k
// rows, a targeted read for (table, rowKey, columnA) touches one row
// instead of decoding a 50-key JSON blob. Upsert-on-conflict replaces
// a single row when one column advances. The row count is bounded by
// (rows × columns_per_row) which is proportional to the existing
// application row count.
//
// WHY the table name is a parameter (not hardcoded):
// CloudKit uses `_ck_sync_meta_cols`; Federation uses `_fed_sync_meta_cols`.
// Both are declared by their respective schema owners (CKSideSchema v6 and
// FederationStateActor v2). ColumnHLCStore is transport-agnostic and receives
// the table name from the caller.

import Foundation
import PersistenceKit
import SubstrateTypes

// MARK: - ColumnHLCStore

/// Stateless namespace for per-column HLC side-table CRUD.
///
/// Callers must ensure the target side table exists (via
/// `CKSideSchema.ensure(storage:)` or `ensureFedSyncMetaTable`) before
/// calling any of its functions (ColumnHLCStore+Read.swift, +Write.swift and
/// +Clear.swift).
public enum ColumnHLCStore {}
