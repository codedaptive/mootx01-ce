/// True when `name` is reserved for SQLite: its first seven bytes are `sqlite_`,
/// compared ASCII case-insensitively. This is the rule SQLite applies to object
/// names (sqlite3CheckObjectName), so `sqlite1` and `SQLiteCache` are not reserved.
/// The name is taken as raw bytes because a name read from the file need not be
/// valid UTF-8. A reserved-name object is skipped only when `known_internal_object`
/// accepts it; the sqlite_sequence rows are folded by the sequence digest, not as
/// a table.
pub(crate) fn is_reserved_name(name: impl AsRef<[u8]>) -> bool {
    name.as_ref()
        .get(..7)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"sqlite_"))
}
