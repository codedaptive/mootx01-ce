use crate::estate_digest_type::EstateDigest;
use crate::fnv::{fold, FNV_BASIS};
use crate::is_reserved_name::is_reserved_name;
use crate::schema_digest::schema_digest;
use crate::sequence_digest::sequence_digest;
use crate::table_digest::table_digest;

/// The error for a table whose name is not valid UTF-8. The rows of a table are
/// read with a statement that names it, and rusqlite takes the statement text as
/// `&str`, so such a table cannot be read; the digest fails rather than skip it.
/// The name prints through `escaped_for_display` after a lossy decode.
fn non_utf8_table_error(raw: &[u8]) -> rusqlite::Error {
    rusqlite::Error::SqliteFailure(
        rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_ERROR),
        Some(format!(
            "table {}: its name is not valid UTF-8, so its rows cannot be read and would not be digested",
            estate_encryption::escaped_for_display(&String::from_utf8_lossy(raw))
        )),
    )
}

/// The whole-estate digest, ESTATEENCRYPTION_SPEC § 10.1 "Total". The schema digest,
/// each listed table in BINARY name order (user tables only: the schema digest has
/// already failed on any reserved-name object that is not internal, and the
/// internal reserved tables are not listed), and the sequence digest are computed
/// in that order. Fails on a `sqlite_master` type other than the four lowercase
/// spellings and on a reserved-name object that is not internal (see
/// `schema_digest`), when any table's rowid cannot be read (see `rowid_alias`),
/// and on a table whose name is not valid UTF-8 (see `non_utf8_table_error`).
pub(crate) fn estate_digest(conn: &rusqlite::Connection) -> rusqlite::Result<EstateDigest> {
    let schema = schema_digest(conn)?;

    let mut stmt = conn.prepare("SELECT name FROM main.sqlite_master WHERE type='table' ORDER BY name;")?;
    let names: Vec<String> = stmt
        .query_map([], |r| {
            let raw = r.get_ref(0)?.as_bytes()?;
            String::from_utf8(raw.to_vec()).map_err(|_| non_utf8_table_error(raw))
        })?
        .collect::<rusqlite::Result<_>>()?;

    let mut total = FNV_BASIS;
    fold(&mut total, &schema.1.to_be_bytes());
    let mut tables = Vec::with_capacity(names.len());
    for name in names.into_iter().filter(|n| !is_reserved_name(n)) {
        let (rows, digest) = table_digest(conn, &name)?;
        fold(&mut total, &(name.len() as u64).to_be_bytes());
        fold(&mut total, name.as_bytes());
        fold(&mut total, &digest.to_be_bytes());
        tables.push((name, rows, digest));
    }

    let sequence = sequence_digest(conn)?;
    fold(&mut total, &sequence.1.to_be_bytes());
    Ok(EstateDigest {
        schema,
        tables,
        sequence,
        total,
    })
}
