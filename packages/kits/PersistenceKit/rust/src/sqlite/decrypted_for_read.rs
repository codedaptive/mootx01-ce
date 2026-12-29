//! A row's values with its protected columns opened for reading.

use super::*;

/// Decrypt `table`'s protected columns when the row carries a non-null
/// `keyID` that matches the estate's key identifier. Returns `values`
/// unchanged for Plaintext and FullDatabase modes, for a table that declares
/// no protected columns, or for rows with no/empty/mismatched keyID.
///
/// `table` is required and has no default, for the same reason it is on
/// `encrypted_for_write`: read and write must agree on which columns are
/// sealed, and only an explicit table name can guarantee that.
///
/// A protected column opens when it holds a blob envelope (SQLite) or the
/// envelope as text in the exact form `pg_bind_value` writes for PostgreSQL's
/// TEXT columns: `"\x"` followed by an even-length run of lowercase hex that
/// decodes to at least 28 bytes (12 nonce + 16 tag). Because text in that form
/// is opened, a plaintext value in that form fails to decrypt and is an error.
/// Any other value in a protected column passes through untouched. That is
/// what lets an estate written before a column joined the protected set keep
/// reading correctly alongside newly sealed rows.
///
/// Key mismatch (keyID present but different from this estate's id): pass
/// through unchanged — the row was sealed under a different key we cannot
/// open.
pub(crate) fn decrypted_for_read(
    values: BTreeMap<String, TypedValue>,
    table: &str,
    config: &EstateEncryptionConfig,
    provider: &dyn AeadProvider,
) -> StorageResult<BTreeMap<String, TypedValue>> {
    // No per-row decrypt for Plaintext or FullDatabase; only RowEncryption rows
    // carry a content envelope to open here.
    if !config.uses_row_crypto() {
        return Ok(values);
    }
    let (key, estate_key_id) = match (&config.key, &config.key_identifier) {
        (Some(k), Some(id)) => (k, id),
        _ => return Ok(values),
    };
    // Row must carry a non-empty keyID matching this estate's key.
    let row_key_id = match values.get(KEY_ID_COL) {
        Some(TypedValue::Text(id)) if !id.is_empty() => id.clone(),
        _ => return Ok(values),
    };
    if &row_key_id != estate_key_id {
        // Row sealed under a different key; pass through (ciphertext stays).
        return Ok(values);
    }
    // A protected column opens when it holds an envelope produced by
    // `encrypted_for_write`, as a blob or in PostgreSQL's hex text form; any
    // other value passes through unchanged.
    let mut out = values;
    for column in protected_cols_for_table(table) {
        let envelope = match out.get(*column) {
            Some(TypedValue::Blob(b)) => b.clone(),
            Some(TypedValue::Text(s)) => match hex_text_envelope(s) {
                Some(bytes) => bytes,
                None => continue,
            },
            _ => continue,
        };
        let plaintext_bytes = provider
            .decrypt(&envelope, key)
            .map_err(|e| StorageError::BackendError { underlying: e })?;
        let plaintext =
            String::from_utf8(plaintext_bytes).map_err(|e| StorageError::BackendError {
                underlying: format!("decrypted_for_read: UTF-8 decode failed: {e}"),
            })?;
        out.insert((*column).to_string(), TypedValue::Text(plaintext));
    }
    Ok(out)
}

/// The envelope bytes of `text` when it is in the sealed text form
/// PostgreSQL stores: `"\x"`, then an even-length run of lowercase hex
/// decoding to at least 28 bytes, the AES-GCM nonce (12) plus tag (16).
/// `None` for any other text.
fn hex_text_envelope(text: &str) -> Option<Vec<u8>> {
    const MIN_ENVELOPE_LEN: usize = 12 + 16;
    let digits = text.strip_prefix("\\x")?.as_bytes();
    if digits.len() % 2 != 0 || digits.len() / 2 < MIN_ENVELOPE_LEN {
        return None;
    }
    digits
        .chunks_exact(2)
        .map(|pair| Some((lowercase_hex_digit(pair[0])? << 4) | lowercase_hex_digit(pair[1])?))
        .collect()
}

fn lowercase_hex_digit(digit: u8) -> Option<u8> {
    match digit {
        b'0'..=b'9' => Some(digit - b'0'),
        b'a'..=b'f' => Some(digit - b'a' + 10),
        _ => None,
    }
}
