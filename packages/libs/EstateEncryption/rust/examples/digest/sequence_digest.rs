use crate::encode_value::encode_value;
use crate::fnv::{fold, FNV_BASIS};

/// (entries, digest) of the sequence digest, ESTATEENCRYPTION_SPEC § 10.1 "Sequence
/// digest".
///
/// When sqlite_master has no row named exactly `sqlite_sequence` (no AUTOINCREMENT
/// table exists), the digest folds the single byte 0x00 and `entries` is None.
/// Otherwise it folds 0x01, then each `sqlite_sequence` row as (name, seq), each
/// encoding followed by 0x1f, then a 0x1e byte. The sqlite_sequence rowid is
/// SQLite's internal bookkeeping and is not folded.
pub(crate) fn sequence_digest(conn: &rusqlite::Connection) -> rusqlite::Result<(Option<u64>, u64)> {
    let mut acc = FNV_BASIS;
    let present: i64 = conn.query_row(
        "SELECT count(*) FROM main.sqlite_master WHERE name = 'sqlite_sequence';",
        [],
        |r| r.get(0),
    )?;
    if present == 0 {
        fold(&mut acc, &[0x00]);
        return Ok((None, acc));
    }
    fold(&mut acc, &[0x01]);
    let mut q = conn.prepare("SELECT name, seq FROM main.sqlite_sequence ORDER BY name, seq;")?;
    let mut it = q.query([])?;
    let mut entries = 0u64;
    let mut buf: Vec<u8> = Vec::new();
    while let Some(row) = it.next()? {
        entries += 1;
        buf.clear();
        encode_value(&mut buf, row.get_ref(0)?);
        buf.push(0x1f);
        encode_value(&mut buf, row.get_ref(1)?);
        buf.push(0x1f);
        buf.push(0x1e);
        fold(&mut acc, &buf);
    }
    Ok((Some(entries), acc))
}
