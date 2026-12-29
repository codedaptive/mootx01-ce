/// The ORDER BY terms that put the rows of WITHOUT ROWID table `table` in the
/// order of its primary-key index, comma-joined.
///
/// The key columns come from the index itself (the `pragma_index_list` row whose
/// origin is `pk`, read with `pragma_index_xinfo`, key columns only, in key
/// order), not from the column declarations. The two differ: in
/// `CREATE TABLE w(k COLLATE NOCASE, v, PRIMARY KEY(k COLLATE BINARY))` the
/// column collates NOCASE and the key BINARY, and a bare `ORDER BY "k"` would use
/// NOCASE, tie 'a' with 'A', and leave their order to the query plan (an extra
/// index changes it). Each term is `"<column>" COLLATE "<collation>"`, plus
/// ` DESC` when the key column is descending, so the order is the index's order.
/// A WITHOUT ROWID table always has a primary key, so the list is never empty.
/// A collation SQLite does not know on this connection makes the query fail.
pub(crate) fn primary_key_order(conn: &rusqlite::Connection, table: &str) -> rusqlite::Result<String> {
    // 'main' pins the schema: the digest reads only the main schema.
    let index: String = conn.query_row(
        "SELECT name FROM pragma_index_list(?1, 'main') WHERE origin = 'pk';",
        rusqlite::params![table],
        |r| r.get(0),
    )?;
    let mut keys = conn.prepare(
        "SELECT name, coll, \"desc\" FROM pragma_index_xinfo(?1, 'main') \
         WHERE key = 1 ORDER BY seqno;",
    )?;
    let terms = keys
        .query_map([&index], |r| {
            let name: String = r.get(0)?;
            let coll: String = r.get(1)?;
            let descending: i64 = r.get(2)?;
            Ok(format!(
                "{} COLLATE {}{}",
                estate_encryption::sql_identifier_quoted(&name),
                estate_encryption::sql_identifier_quoted(&coll),
                if descending == 1 { " DESC" } else { "" }
            ))
        })?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    Ok(terms.join(", "))
}
