// MARK: - RowID

/// Stable row identifier — the string id stored on every noun row
/// (drawer, tunnel, kg fact, diary entry). Declared as a type alias
/// rather than a wrapping newtype because every noun's row id column
/// is already TEXT PRIMARY KEY and round-trips through SQLite as a
/// plain string; a newtype would require an extra string conversion on
/// every bind/column call without semantic gain.
pub type RowID = String;
