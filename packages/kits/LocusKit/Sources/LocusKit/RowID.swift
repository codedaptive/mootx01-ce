// MARK: - RowID

/// Stable row identifier — the string id stored on every noun row
/// (drawer, tunnel, kg fact, diary entry). Opaque to callers; Estate
/// verbs accept and return `RowID` values rather than raw `String` so
/// the type signature documents intent.
///
/// Declared as a typealias rather than a wrapping struct because every
/// noun's row id column is already `TEXT PRIMARY KEY` and round-trips
/// through SQLite as `String`; a wrapping type would require a String
/// dance on every bind/column without semantic gain.
public typealias RowID = String
