// The literal digests in this module come from the R-76 encoding in
// ESTATEENCRYPTION_SPEC § 10.1: rowid folding in table digests, and the schema
// and sequence digests. They were computed independently of this code by a
// Python script (python3 sqlite3 and its own FNV-1a) that reads that encoding
// and not the Rust sources. Each literal is a 16-digit lowercase hex digest,
// the same text the example prints.

use super::*;
use crate::encode_value::encode_value;
use crate::is_reserved_name::is_reserved_name;
use crate::known_internal_object::{
    known_internal_object, SQLITE_SEQUENCE_SQL, SQLITE_STAT1_SQL, SQLITE_STAT4_SQL,
};
use crate::rowid_alias::rowid_alias;
use crate::schema_digest::schema_digest;
use crate::sequence_digest::sequence_digest;
use crate::table_digest::table_digest;
use rusqlite::types::ValueRef;
use rusqlite::types::Value;
use std::path::PathBuf;
use rusqlite::{params, params_from_iter, Connection};

#[path = "tests/change_tests.rs"]
mod change_tests;
#[path = "tests/encode_value_tests.rs"]
mod encode_value_tests;
#[path = "tests/export_rowid_tests.rs"]
mod export_rowid_tests;
#[path = "tests/fixtures_db.rs"]
mod fixtures_db;
#[path = "tests/fixtures_forged.rs"]
mod fixtures_forged;
#[path = "tests/fixtures_shape_db.rs"]
mod fixtures_shape_db;
#[path = "tests/forged_internal_table_tests.rs"]
mod forged_internal_table_tests;
#[path = "tests/forged_schema_tests.rs"]
mod forged_schema_tests;
#[path = "tests/internal_object_tests.rs"]
mod internal_object_tests;
#[path = "tests/key_hex_message_tests.rs"]
mod key_hex_message_tests;
#[path = "tests/key_order_tests.rs"]
mod key_order_tests;
#[path = "tests/main_schema_tests.rs"]
mod main_schema_tests;
#[path = "tests/non_utf8_name_tests.rs"]
mod non_utf8_name_tests;
#[path = "tests/reserved_name_tests.rs"]
mod reserved_name_tests;
#[path = "tests/rowid_tests.rs"]
mod rowid_tests;
#[path = "tests/single_value_tests.rs"]
mod single_value_tests;
#[path = "tests/vector_tests.rs"]
mod vector_tests;

use fixtures_db::*;
use fixtures_shape_db::*;
use fixtures_forged::*;

fn hex16(digest: u64) -> String {
    hex(&digest.to_be_bytes())
}

/// The bytes `encode_value` appends for one value.
fn encoded(value: ValueRef<'_>) -> Vec<u8> {
    let mut out = Vec::new();
    encode_value(&mut out, value);
    out
}

/// (rows, digest) of a database holding one table `t` with one column `v`.
/// The column is declared with no type, so SQLite keeps the storage class
/// the value was bound with. The one row has rowid 1, which R-76 folds.
fn single_value_digest(value: Value) -> (u64, u64) {
    let conn = estate_encryption::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .expect("open in-memory database");
    conn.execute("CREATE TABLE t(v);", []).expect("create t");
    conn.execute("INSERT INTO t(v) VALUES (?1);", params![value])
        .expect("insert one value");
    table_digest(&conn, "t").expect("table digest")
}
