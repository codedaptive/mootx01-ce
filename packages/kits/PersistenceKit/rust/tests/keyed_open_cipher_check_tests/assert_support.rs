//! Setup: the keyed shard writer, the refusal assertions and the attached-schema probe.

use super::*;

/// Writes a keyed shard holding `rows` (id, val), as the bulk importer does.
pub(super) fn write_keyed_shard(path: &str, config: &EstateConfiguration, rows: &[(&str, &str)]) {
    let shard = SqliteShard::create(path, config).expect("the shard is created");
    shard.exec(SHARD_DDL).unwrap();
    let values: Vec<Vec<TypedValue>> = rows
        .iter()
        .map(|(id, v)| vec![TypedValue::Text(id.to_string()), TypedValue::Text(v.to_string())])
        .collect();
    shard.insert("items", &["id", "val"], &values).unwrap();
    shard.close().unwrap();
}

/// The refusal is `BackendError` naming the check. Neither its text nor its
/// Debug form carries the key's hex.
pub(super) fn assert_cipher_refusal(err: &StorageError, key: &[u8], what: &str) {
    let StorageError::BackendError { underlying } = err else {
        panic!("{what}: expected a BackendError from the cipher check, got {err:?}");
    };
    assert!(
        underlying.contains("cipher status"),
        "{what}: the refusal must name the cipher status check: {underlying}"
    );
    let key_hex = hex(key);
    assert!(!underlying.contains(&key_hex), "{what}: the refusal must not echo the key");
    assert!(!format!("{err:?}").contains(&key_hex), "{what}: the Debug form must not echo the key");
}

/// A raw-connection refusal must not echo the key either.
pub(super) fn assert_no_key_echo(err: &rusqlite::Error, key: &[u8], what: &str) {
    let key_hex = hex(key);
    assert!(!err.to_string().contains(&key_hex), "{what}: the refusal must not echo the key");
    assert!(!format!("{err:?}").contains(&key_hex), "{what}: the refusal's Debug form must not echo the key");
}

/// The byte length of a file, or zero when the file is absent.
pub(super) fn len_or_zero(path: &str) -> u64 {
    std::fs::metadata(path).map(|m| m.len()).unwrap_or(0)
}

/// The names of the databases attached to a connection, from `PRAGMA database_list`.
pub(super) fn attached_names(conn: &rusqlite::Connection) -> Vec<String> {
    let mut stmt = conn.prepare("PRAGMA database_list").unwrap();
    stmt.query_map([], |r| r.get::<_, String>(1)).unwrap().map(|name| name.unwrap()).collect()
}
