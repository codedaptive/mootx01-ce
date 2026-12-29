use std::path::Path;

/// True when an estate's database file exists at `database` (the catalog
/// record's `database_path`).
pub(crate) fn estate_exists(database: &Path) -> bool {
    database.exists()
}
