//! `validate_table_exists_name`: the name checks every `Storage::table_exists` runs first, and the reserved prefix.

use crate::error::{StorageError, StorageResult};

/// The prefix of every kit-internal table (`_storagekit_meta`,
/// `_storagekit_migrations`, `_storagekit_audit`, `_storagekit_blobs`).
/// `Storage::table_exists` refuses a name under it;
/// `Storage::audit_table_exists` answers for `_storagekit_audit`.
const RESERVED_TABLE_PREFIX: &str = "_storagekit_";

/// The two name checks every `Storage::table_exists` runs before it touches a
/// catalog or any state, in the contract's order: the name must be a plain
/// identifier (`InvalidIdentifier`), then it must not sit under the reserved
/// `_storagekit_` prefix (`InvalidQuery { detail: "reserved table name:
/// <name>" }`).
///
/// `fold_ascii_case` is true for SQLite, which folds ASCII case when it
/// resolves a table name, so `_STORAGEKIT_meta` would find the reserved table
/// there and is refused too. PostgreSQL and InMemory resolve names exactly,
/// so their prefix check is exact. The slice is safe because
/// `validate_sql_identifier` has already limited the name to ASCII.
pub(crate) fn validate_table_exists_name(name: &str, fold_ascii_case: bool) -> StorageResult<()> {
    crate::error::validate_sql_identifier(name)?;
    let reserved = match name.get(..RESERVED_TABLE_PREFIX.len()) {
        Some(prefix) if fold_ascii_case => prefix.eq_ignore_ascii_case(RESERVED_TABLE_PREFIX),
        Some(prefix) => prefix == RESERVED_TABLE_PREFIX,
        None => false,
    };
    if reserved {
        return Err(StorageError::InvalidQuery {
            detail: format!("reserved table name: {name}"),
        });
    }
    Ok(())
}
