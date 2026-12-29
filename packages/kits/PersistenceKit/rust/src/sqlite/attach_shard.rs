//! Attach a bulk-import shard database to the estate connection.

use super::*;

/// ATTACH the shard file at `shard_path` as `shard` under `key_hex`, the
/// estate's whole-file key, or `KEY ''` when the estate has none (`None` or
/// empty). The key is interpolated as the raw-key literal (a BOUND key
/// parameter would take SQLCipher's passphrase-KDF path and derive a
/// different key), so it goes through `raw_key_hex_literal` first: a key that
/// is not 64 ASCII hex bytes is `InvalidConfiguration`, never attached as
/// `KEY ''` in its place. `KEY ''` rather than no KEY clause: on the no-key
/// branch SQLCipher applies its codec to the attachment whenever the main
/// database reserves page bytes, which would reject a plaintext shard; an
/// explicit empty key skips the codec. The shard path is bound, never
/// interpolated. After a keyed ATTACH, an inactive or unreadable cipher status
/// on `shard` returns `BackendError` carrying the cipher-check text, with the
/// shard detached before the refusal returns.
pub(super) fn attach_shard(conn: &Connection, shard_path: &str, key_hex: Option<&str>) -> StorageResult<()> {
    match crate::encryption::raw_key_hex_literal(key_hex)? {
        Some(literal) => {
            // The error names a placeholder, never the SQL, which carries the key.
            conn.execute(&format!("ATTACH DATABASE ?1 AS shard KEY {literal}"), rusqlite::params![shard_path])
                .map_err(|e| map_sql_err(e, "<attach shard>"))?;
            if let Err(error) = estate_encryption::require_cipher_active(conn, "shard") {
                let _ = conn.execute_batch("DETACH DATABASE shard");
                return Err(StorageError::BackendError { underlying: error.to_string() });
            }
            Ok(())
        }
        None => conn.execute("ATTACH DATABASE ?1 AS shard KEY ''", rusqlite::params![shard_path])
            .map(|_| ())
            .map_err(|e| map_sql_err(e, "<attach shard>")),
    }
}
