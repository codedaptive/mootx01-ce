use crate::encode_value::encode_value;
use crate::fnv::{fold, FNV_BASIS};
use crate::is_reserved_name::is_reserved_name;
use crate::known_internal_object::known_internal_object;
use rusqlite::types::ValueRef;

/// The error for a reserved-name object that is not a known internal object. The
/// type and name come from the file being checked, so both print through
/// `escaped_for_display` (a lossy UTF-8 decode first: the bytes need not be UTF-8).
fn reserved_object_error(kind: &[u8], name: &[u8]) -> rusqlite::Error {
    rusqlite::Error::SqliteFailure(
        rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_ERROR),
        Some(format!(
            "sqlite_master holds the {} {}, whose name is reserved for SQLite but which is not an object SQLite creates itself (its type, tbl_name or sql differs), so its content would not be digested",
            estate_encryption::escaped_for_display(&String::from_utf8_lossy(kind)),
            estate_encryption::escaped_for_display(&String::from_utf8_lossy(name))
        )),
    )
}

/// The error for a `sqlite_master` row whose type is not exactly `table`, `index`,
/// `view` or `trigger`. Type and name come from the file, so both print through
/// `escaped_for_display` after a lossy UTF-8 decode.
fn unknown_type_error(kind: &[u8], name: &[u8]) -> rusqlite::Error {
    rusqlite::Error::SqliteFailure(
        rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_ERROR),
        Some(format!(
            "sqlite_master holds an object of type {} named {}; only table, index, view and trigger, spelled in lowercase, are digested, so its content would not be",
            estate_encryption::escaped_for_display(&String::from_utf8_lossy(kind)),
            estate_encryption::escaped_for_display(&String::from_utf8_lossy(name))
        )),
    )
}

/// The error for a `sqlite_master` row whose type or name is not stored as TEXT.
/// The values are shown through a lossy decode of their bytes (a NULL, INTEGER
/// or REAL as its SQLite type name) and `escaped_for_display`.
fn non_text_row_error(kind: ValueRef<'_>, name: ValueRef<'_>) -> rusqlite::Error {
    let shown = |v: ValueRef<'_>| match v {
        ValueRef::Text(b) | ValueRef::Blob(b) => {
            estate_encryption::escaped_for_display(&String::from_utf8_lossy(b))
        }
        other => format!("{:?}", other.data_type()),
    };
    rusqlite::Error::SqliteFailure(
        rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_ERROR),
        Some(format!(
            "sqlite_master holds an object of type {} named {} whose type or name is not stored as TEXT, so the table list would not read it",
            shown(kind),
            shown(name)
        )),
    )
}

/// (objects, digest) of the schema digest, ESTATEENCRYPTION_SPEC § 10.1 "Schema
/// digest".
///
/// Reads every `sqlite_master` row in (type, name) BINARY order. A row whose type
/// or name is not stored as TEXT fails the digest (`non_text_row_error`), and so
/// does one whose type is not exactly `table`, `index`, `view` or `trigger`
/// (`unknown_type_error`). A row whose name
/// is reserved is skipped when `known_internal_object` accepts it and otherwise
/// fails the digest (`reserved_object_error`). Each folded row is the encoding of
/// type, name, tbl_name and sql, each followed by 0x1f, then a 0x1e byte. A NULL
/// sql folds as the NULL tag alone. `objects` counts the rows folded. rootpage is
/// not folded because it differs between physical copies of the same schema.
pub(crate) fn schema_digest(conn: &rusqlite::Connection) -> rusqlite::Result<(u64, u64)> {
    let mut acc = FNV_BASIS;
    let mut objects = 0u64;
    let mut q = conn.prepare("SELECT type, name, tbl_name, sql FROM main.sqlite_master ORDER BY type, name;")?;
    let mut it = q.query([])?;
    let mut buf: Vec<u8> = Vec::new();
    while let Some(row) = it.next()? {
        // Raw bytes: an index, trigger or view name is not required to be UTF-8.
        // Type and name must be stored as TEXT. The table list and the
        // sqlite_sequence presence query compare them in SQL, where a BLOB never
        // equals TEXT, while SQLite's loader reads a BLOB `table` as a table; a
        // byte check here alone would pass a row those queries then miss.
        let (kind, name) = match (row.get_ref(0)?, row.get_ref(1)?) {
            (ValueRef::Text(kind), ValueRef::Text(name)) => (kind, name),
            (kind, name) => return Err(non_text_row_error(kind, name)),
        };
        // SQLite's loader matches the type ASCII case-insensitively, so a row
        // forged through writable_schema with type `TABLE` is a live table that the
        // table list (`type='table'`, exact) would not read. Only the four exact
        // spellings SQLite writes are accepted; any other type fails the digest.
        if !matches!(kind, b"table" | b"index" | b"view" | b"trigger") {
            return Err(unknown_type_error(kind, name));
        }
        if is_reserved_name(name) {
            if !known_internal_object(kind, name, row.get_ref(2)?, row.get_ref(3)?) {
                return Err(reserved_object_error(kind, name));
            }
            continue;
        }
        objects += 1;
        buf.clear();
        for i in 0..4 {
            encode_value(&mut buf, row.get_ref(i)?);
            buf.push(0x1f);
        }
        buf.push(0x1e);
        fold(&mut acc, &buf);
    }
    Ok((objects, acc))
}
