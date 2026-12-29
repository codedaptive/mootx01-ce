//! Test seam: read an integer PRAGMA back from a storage's or a shard's own
//! connection. Compiled only under `cfg(test)` or the `test-support` feature;
//! the twin of the Swift port's internal `pragmaInt64`. The `SqliteStorage`
//! and `SqliteShard` impls live in the `sqlite_storage` and `sqlite_shard`
//! submodules; this module holds the PRAGMA reader they share.

use super::map_sql_err;
use crate::error::{StorageError, StorageResult};
use rusqlite::Connection;

mod sqlite_shard;
mod sqlite_storage;

// The name is spliced into the SQL text (PRAGMA takes no bound parameters),
// so only a bare lowercase identifier is let through.
fn read_pragma(conn: &Connection, name: &str) -> StorageResult<i64> {
    if !valid_pragma_name(name) {
        return Err(StorageError::BackendError {
            underlying: format!("pragma_i64: refused PRAGMA name {name:?}: only a-z and _ are allowed"),
        });
    }
    conn.query_row(&format!("PRAGMA {name}"), [], |r| r.get::<_, i64>(0))
        .map_err(|e| map_sql_err(e, "<pragma>"))
}

fn valid_pragma_name(name: &str) -> bool {
    !name.is_empty() && name.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
}

#[cfg(test)]
mod tests {
    use super::valid_pragma_name;

    #[test]
    fn lowercase_names_with_underscores_are_valid() {
        assert!(valid_pragma_name("cache_size"));
        assert!(valid_pragma_name("temp_store"));
        assert!(valid_pragma_name("journal_size_limit"));
    }

    #[test]
    fn empty_uppercase_digits_spaces_and_punctuation_are_refused() {
        for name in ["", "Cache", "CACHE_SIZE", "x;drop", "a b", "cache_size2", "cache-size", "é"] {
            assert!(!valid_pragma_name(name), "{name:?} should be refused");
        }
    }
}
