use std::path::Path;

use rusqlite::{Connection, OpenFlags};

use super::mem_palace_import_budget::MemPalaceImportBudget;
use crate::error::{open_refusal, VaultKitError};

/// Open a foreign SQLite file strictly read-only, with `budget`'s
/// progress guard installed. `NO_MUTEX` matches rusqlite's default
/// single-threaded-connection model; no create, no write — the palace is
/// never mutated, structurally.
pub(crate) fn open_read_only(
    path: &Path,
    budget: &MemPalaceImportBudget,
) -> Result<Connection, VaultKitError> {
    let mut conn = persistence_kit::sqlite_open_v2(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(open_refusal)?
    .map_err(|e| {
        VaultKitError::AdapterError(format!(
            "cannot open {} read-only: {e}",
            path.display()
        ))
    })?;
    budget.install_progress_guard(&mut conn)?;
    Ok(conn)
}
