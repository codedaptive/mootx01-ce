use crate::encode_value::encode_value;
use crate::fnv::{fold, FNV_BASIS};
use crate::primary_key_order::primary_key_order;
use crate::rowid_alias::rowid_alias;

/// (rows, digest) of one table, per ESTATEENCRYPTION_SPEC § 10.1 "Table digest".
///
/// A rowid table, virtual tables included, is read as
/// `SELECT <alias>, * FROM <table> ORDER BY <alias>`, where `<alias>` comes from
/// `rowid_alias`. Each row folds its rowid (the INTEGER encoding, then 0x1d),
/// then each column (its encoding, then 0x1f), then 0x1e.
///
/// A WITHOUT ROWID table has no rowid. It is read as `SELECT * FROM <table>
/// ORDER BY <primary-key terms>` (see `primary_key_order`), and each row folds
/// its columns only. The ORDER BY is required: a plain scan of such a table can
/// return rows in index order rather than key order.
///
/// `rows` is the count read and is printed, not folded. A table that
/// `pragma_table_list` does not report is an error.
pub(crate) fn table_digest(conn: &rusqlite::Connection, table: &str) -> rusqlite::Result<(u64, u64)> {
    let quoted = estate_encryption::sql_identifier_quoted(table);
    // wr = 1 for a WITHOUT ROWID table. pragma_table_list needs SQLite >= 3.37;
    // the vendored build is 3.53.1.
    let without_rowid: i64 = conn.query_row(
        "SELECT wr FROM pragma_table_list WHERE schema='main' AND name=?1;",
        rusqlite::params![table],
        |r| r.get(0),
    )?;
    let (select, order_by, has_rowid) = if without_rowid == 1 {
        ("*".to_string(), primary_key_order(conn, table)?, false)
    } else {
        let alias = rowid_alias(conn, table)?;
        (format!("{alias}, *"), alias.to_string(), true)
    };

    let mut acc = FNV_BASIS;
    let mut rows = 0u64;
    // `main.` pins the schema: an unqualified name resolves temp first, so a temp
    // table of the same name would be read in place of the main one. The ORDER BY
    // on a rowid table is defensive: SQLite 3.53.1 already plans `SELECT rowid, *`
    // as a table scan in rowid order, so no fixture can tell it apart and no test
    // pins it; it keeps the order fixed if a later SQLite picks an index scan.
    let mut q = conn.prepare(&format!(
        "SELECT {select} FROM main.{quoted} ORDER BY {order_by};"
    ))?;
    let cols = q.column_count();
    let first_value = usize::from(has_rowid);
    let mut it = q.query([])?;
    let mut buf: Vec<u8> = Vec::new();
    while let Some(row) = it.next()? {
        rows += 1;
        if has_rowid {
            buf.clear();
            encode_value(&mut buf, row.get_ref(0)?);
            buf.push(0x1d);
            fold(&mut acc, &buf);
        }
        for i in first_value..cols {
            buf.clear();
            encode_value(&mut buf, row.get_ref(i)?);
            buf.push(0x1f);
            fold(&mut acc, &buf);
        }
        fold(&mut acc, b"\x1e");
    }
    Ok((rows, acc))
}
