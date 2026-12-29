//! Rowid preservation in `export_encrypted_copy`.
//!
//! The copy keeps each table's rowids, so a gap left by a `DELETE` in the source is
//! the same gap in the copy. The engine's copy step (`sqlcipher_export`) on its own
//! renumbers a table that has no index and no INTEGER PRIMARY KEY: the survivors
//! come back as 1, 2, 3 in scan order. The ROWID PASS requires
//! the copy to keep the source's rowids for those tables. Vectors 1, 5, 6 (trg
//! rowids), 7 and 8 test that requirement. Vectors 2, 3, 4, 6 (trigger log), 9 and
//! 10 test behaviour the engine's copy already has, and they must keep holding.
//!
//! The copy is byte-faithful or the export fails. Vectors 11 to 14 are sources whose
//! rows break their own declared schema, which SQL cannot build, so each is forged
//! with `writable_schema`. The ROWID PASS must refuse the first three with the
//! rewritten-rows failure, and it must copy the fourth as it stands. Vector 15 and
//! the `af2`, `D` and `sqlite_` tests pin behaviour the engine already has, and the
//! trigger tripwire's broken-precondition test shows the tripwire can fail. Vector 17
//! pins a fail-safe: a table whose stored type is upper case is refused, and no copy
//! is left behind.
//!
//! Each test works in its own scratch directory under the system temp dir and
//! removes it on drop, so a failing assertion leaves nothing behind.
//!
//! The vectors are split by behaviour into the modules below; the key, the source and copy
//! helpers they share are in `support`.

mod support;

mod autoincrement;
mod column_shapes;
mod forged_schema;
mod rowid_gaps;
mod statistics_tables;
mod trigger_table;
mod upper_case_table_type;
