//! A row's values with its protected columns sealed for writing.

use super::*;

/// Encrypt `table`'s protected text columns and stamp `keyID` when the
/// estate uses per-row encryption (RowEncryption). Returns `values`
/// unchanged for Plaintext mode, for a table that declares no protected
/// columns, or for rows that carry no protected text.
///
/// `table` is required and has no default. A defaulted table name would
/// re-create the untargeted by-name interception this seam exists to
/// remove; making the compiler enumerate the call sites is the control
/// that keeps a new backend from silently sealing the wrong table.
///
/// Empty-string text is passed through unsealed: the only empty-text
/// write in the schema is the expunge/zeroization scrub (`content = ""`),
/// which must stay a plaintext-empty erasure marker — the same exemption
/// `assert_content_key_id_invariant` documents. A
/// representation-only UPDATE (a value map with "ssc_facts" but no
/// "content") is sealed and keyID-stamped exactly like a content write.
pub(crate) fn encrypted_for_write(
    values: BTreeMap<String, TypedValue>,
    table: &str,
    config: &EstateEncryptionConfig,
    provider: &dyn AeadProvider,
) -> StorageResult<BTreeMap<String, TypedValue>> {
    // No per-row crypto for Plaintext (no key) or FullDatabase (the whole file
    // is SQLCipher-encrypted at the connection layer). Only RowEncryption seals
    // the protected columns here.
    if !config.uses_row_crypto() {
        return Ok(values);
    }
    let (key, key_id) = match (&config.key, &config.key_identifier) {
        (Some(k), Some(id)) => (k, id),
        // Encrypting mode but missing key or id — config invariant broken;
        // pass through rather than panic so the issue surfaces at write.
        _ => return Ok(values),
    };
    let mut out = values;
    let mut sealed_any = false;
    for column in protected_cols_for_table(table) {
        let plaintext = match out.get(*column) {
            Some(TypedValue::Text(t)) if !t.is_empty() => t.as_bytes().to_vec(),
            _ => continue,
        };
        let envelope = provider
            .encrypt(&plaintext, key)
            .map_err(|e| StorageError::BackendError { underlying: e })?;
        out.insert((*column).to_string(), TypedValue::Blob(envelope));
        sealed_any = true;
    }
    if sealed_any {
        out.insert(KEY_ID_COL.to_string(), TypedValue::Text(key_id.clone()));
    }
    Ok(out)
}
