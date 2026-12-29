use rusqlite::types::ValueRef;

/// The `sqlite_master.sql` SQLite writes for `sqlite_sequence`, from the vendored
/// SQLite 3.53.1 (sqlite3EndTable: `CREATE TABLE %Q.sqlite_sequence(name,seq)`).
/// SQLite stores the statement text without the schema qualifier, so the stored
/// text is this one. Confirmed by creating an AUTOINCREMENT table and reading
/// sqlite_master (test `the_internal_tables_sqlite_really_creates_...`).
pub(crate) const SQLITE_SEQUENCE_SQL: &[u8] = b"CREATE TABLE sqlite_sequence(name,seq)";

/// The `sqlite_master.sql` ANALYZE writes for `sqlite_stat1` (openStatTable in
/// analyze.c, aTable[0]: columns `tbl,idx,stat`).
pub(crate) const SQLITE_STAT1_SQL: &[u8] = b"CREATE TABLE sqlite_stat1(tbl,idx,stat)";

/// The `sqlite_master.sql` ANALYZE writes for `sqlite_stat4` when the build
/// defines SQLITE_ENABLE_STAT4 (aTable[1]: columns `tbl,idx,neq,nlt,ndlt,sample`).
/// The vendored build does not define it, so ANALYZE never creates the table
/// there. An estate written by an engine that did define it (the Rust port's
/// earlier bundled SQLCipher 4.5.3) may still carry the table, and populated
/// estates exist, so a stat4 table is accepted in this shape and never in another.
pub(crate) const SQLITE_STAT4_SQL: &[u8] = b"CREATE TABLE sqlite_stat4(tbl,idx,neq,nlt,ndlt,sample)";

/// True when a reserved-name `sqlite_master` row is an object SQLite creates
/// itself, which the digest skips. There are two shapes.
///
/// A table named exactly `sqlite_sequence`, `sqlite_stat1` or `sqlite_stat4`
/// whose `tbl_name` is the same text and whose `sql` is exactly the text above
/// for that name. The name alone is not enough: a file built with
/// `writable_schema` can declare `sqlite_stat4(payload)` or
/// `sqlite_sequence(name,seq,secret)`, SQLite loads it, and a skipped row folds
/// nothing, so content in it (or in a foreign `tbl_name`) would change nothing.
/// `sqlite_stat2` and `sqlite_stat3` are not accepted: the vendored 3.53.1 never
/// creates `sqlite_stat2` (it is not in aTable) and never creates `sqlite_stat3`
/// (aTable lists it with no columns, so ANALYZE has nothing to create) and
/// never reads either, so one in a file is an inert table that this library did
/// not write and whose content nothing would digest.
///
/// Or an index whose name begins exactly `sqlite_autoindex_` and whose `sql` is
/// NULL; it carries no row data, and SQLite refuses to load one whose name does
/// not match an index a constraint implies.
///
/// Names are compared case-sensitively, because SQLite writes these names in
/// lowercase and an uppercase variant is not one it wrote. Every other shape (a
/// view or trigger with such a name, a `sqlite_stat5`, an autoindex with sql) is
/// not internal. `kind` is the `sqlite_master` type column; `tbl_name` and `sql`
/// are the column values as stored, so a NULL, BLOB or INTEGER never matches.
pub(crate) fn known_internal_object(kind: &[u8], name: &[u8], tbl_name: ValueRef<'_>, sql: ValueRef<'_>) -> bool {
    match kind {
        b"table" => {
            let canonical: &[u8] = match name {
                b"sqlite_sequence" => SQLITE_SEQUENCE_SQL,
                b"sqlite_stat1" => SQLITE_STAT1_SQL,
                b"sqlite_stat4" => SQLITE_STAT4_SQL,
                _ => return false,
            };
            matches!(tbl_name, ValueRef::Text(t) if t == name)
                && matches!(sql, ValueRef::Text(s) if s == canonical)
        }
        b"index" => matches!(sql, ValueRef::Null) && name.starts_with(b"sqlite_autoindex_"),
        _ => false,
    }
}
