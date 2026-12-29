//! digest — a content digest of an estate database, for cross-port comparison.
//!
//! Usage: digest <db.sqlite> [key-hex]
//!
//! The key is exactly 64 ASCII hex digits, either case: 32 raw bytes
//! (ESTATEENCRYPTION_SPEC E-2). Anything else prints a fixed message that does
//! not repeat the argument, and exits 2.
//!
//! Emits a `SCHEMA` line, one `name rows=<n> digest=<hex>` line per table, a
//! `SEQUENCE` line and a `TOTAL` line, in that order. The byte encoding is
//! ESTATEENCRYPTION_SPEC § 10.1, and this file with `digest/` is the only code that computes the
//! digest (§ 10.1, P-3). The cross-port tool uses this Rust executable to digest
//! the output of each port (R-76).
//!
//! What it folds (R-76): each column value, tagged by storage class; each row's
//! rowid; each non-reserved object's sqlite_master definition (type, name,
//! tbl_name, sql); and the ROWS of sqlite_sequence (its definition is checked,
//! not folded). It does not fold rootpage, the ROWS of sqlite_stat1 and
//! sqlite_stat4 (planner statistics), or the temp and attached schemas. The
//! printed `objects=`, `rows=` and `entries=` counts are not folded.
//!
//! A reserved name is one whose first seven bytes are `sqlite_`, compared ASCII
//! case-insensitively. A reserved-name object is skipped only when it is a known
//! internal object: the table `sqlite_sequence`, `sqlite_stat1` or
//! `sqlite_stat4` whose tbl_name is its name and whose sql is exactly the text
//! SQLite writes for it (`known_internal_object`; for `sqlite_stat4` that is the
//! text a build defining SQLITE_ENABLE_STAT4 writes), or an index named
//! `sqlite_autoindex_...` with a NULL sql. Any other reserved-name object in
//! sqlite_master (a file built with `writable_schema` can carry one, and SQLite
//! loads it), the three tables with any other definition included, makes the
//! digest fail with an error naming it, because its content would otherwise
//! change nothing. A sqlite_master row whose type or name is not stored as
//! TEXT, or whose type is not exactly `table`, `index`, `view` or `trigger`,
//! fails the digest too: SQLite loads a row typed `TABLE`, or a BLOB `table`, as
//! a table, and the table list reads only the TEXT `type='table'`.
//!
//! The name is printed through `escaped_for_display` (§ 7.1), so a table name
//! holding a control or bidi character cannot alter the output. TOTAL folds the
//! schema digest, then each table's raw name framed by its byte length and its
//! digest, in name order, then the sequence digest. The printed name is never
//! folded.
//!
//! The digest is 64-bit FNV-1a, not a cryptographic hash. Each value folds a
//! tag equal to its SQLite storage class and then its payload: an INTEGER as
//! its i64 bytes, a REAL as its IEEE-754 bit pattern (display text is not
//! exact, so it is not used), TEXT and BLOB length-prefixed, and NULL as the
//! tag alone. A 0x1d byte follows a rowid, a 0x1f byte follows each column, and
//! a 0x1e byte follows each row. Rows are read with an ORDER BY (the rowid for a
//! rowid table; for a WITHOUT ROWID table the key columns of its primary-key
//! index, each with that index's collation and direction), so the digest does
//! not depend on SQLite's scan order. Two databases with the same objects, rows,
//! rowids and sequence rows digest identically regardless of page layout, salt,
//! or IV, which is what a physical clone must preserve and what a byte comparison
//! of two SQLCipher files cannot show. A copy that renumbers rowids digests
//! differently from its source (SPEC § 12).

use std::ffi::OsString;
use std::path::Path;

// The key-hex decoder is shared with convert (common/key_hex.rs). Cargo.toml
// declares this example with test = true, so its test harness runs that file's
// vectors.
#[path = "common/key_hex.rs"]
mod key_hex;

#[path = "digest/encode_value.rs"]
mod encode_value;
#[path = "digest/estate_digest.rs"]
mod estate_digest;
#[path = "digest/estate_digest_type.rs"]
mod estate_digest_type;
#[path = "digest/fnv.rs"]
mod fnv;
#[path = "digest/is_reserved_name.rs"]
mod is_reserved_name;
#[path = "digest/known_internal_object.rs"]
mod known_internal_object;
#[path = "digest/primary_key_order.rs"]
mod primary_key_order;
#[path = "digest/rowid_alias.rs"]
mod rowid_alias;
#[path = "digest/schema_digest.rs"]
mod schema_digest;
#[path = "digest/sequence_digest.rs"]
mod sequence_digest;
#[path = "digest/table_digest.rs"]
mod table_digest;

use estate_digest::estate_digest;
use fnv::hex;

/// The fixed message for a key argument that is not a key (see
/// `key_hex::parse_key_hex`). It never repeats the argument.
const KEY_HEX_MESSAGE: &str = "digest: key-hex must be 64 hex digits (0-9, a-f, A-F)";

fn main() {
    // args_os, not args: see convert.rs. A non-UTF-8 key argument must reach the
    // fixed refusal, not a panic that quotes it.
    let args: Vec<OsString> = std::env::args_os().collect();
    if args.len() < 2 {
        eprintln!("usage: digest <db> [key-hex]");
        std::process::exit(2);
    }
    let key: Option<Vec<u8>> = match args.get(2) {
        None => None,
        Some(h) => match h.to_str().and_then(key_hex::parse_key_hex) {
            Some(key) => Some(key),
            None => {
                // A fixed message: the argument is a key, so it is never echoed.
                eprintln!("{KEY_HEX_MESSAGE}");
                std::process::exit(2);
            }
        },
    };

    let conn = estate_encryption::open_raw(Path::new(&args[1]), key.as_deref())
        .expect("open");

    let d = estate_digest(&conn).expect("digest");
    let (objects, schema) = d.schema;
    println!("SCHEMA objects={objects} digest={}", hex(&schema.to_be_bytes()));
    for (name, rows, digest) in &d.tables {
        println!(
            "{} rows={rows} digest={}",
            estate_encryption::escaped_for_display(name),
            hex(&digest.to_be_bytes())
        );
    }
    let (entries, sequence) = d.sequence;
    match entries {
        Some(n) => println!("SEQUENCE entries={n} digest={}", hex(&sequence.to_be_bytes())),
        None => println!("SEQUENCE absent digest={}", hex(&sequence.to_be_bytes())),
    }
    println!("TOTAL tables={} digest={}", d.tables.len(), hex(&d.total.to_be_bytes()));
}

#[cfg(test)]
#[path = "digest/tests.rs"]
mod tests;
