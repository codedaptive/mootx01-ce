use super::*;

/// Load the estate's persistent Ed25519 identity from `_fed_identity`, or mint
/// a fresh one and persist it (I-8).
///
/// Called by the host at startup.
/// Runs `ensure_fed_sync_meta_table` first so callers need not pre-warm the schema.
///
/// At-rest posture: the estate file is covered by SQLCipher; no custom
/// crypto is applied to the key bytes at this layer.
pub fn load_or_mint_identity(storage: &dyn Storage) -> Result<LocalIdentity, SyncError> {
    ensure_fed_sync_meta_table(storage).map_err(|e| {
        SyncError::schema_refusal(&e, "ensure _fed_sync_meta")
            .unwrap_or_else(|| SyncError::TransportFailure { detail: format!("ensure _fed_sync_meta: {}", e) })
    })?;
    let predicate = StoragePredicate::Eq(
        Column::new(FED_IDENTITY_TABLE.to_string(), "key_id".to_string()),
        TypedValue::Text("local".to_string()),
    );
    let rows = storage
        .row_store()
        .query(FED_IDENTITY_TABLE, Some(&predicate), &[], None, None)
        .map_err(|e| SyncError::TransportFailure { detail: e.to_string() })?;
    if let Some(row) = rows.into_iter().next() {
        if let Some(TypedValue::Blob(secret_bytes)) = row.get("secret_key") {
            if secret_bytes.len() == SECRET_KEY_LENGTH {
                let mut arr = [0u8; SECRET_KEY_LENGTH];
                arr.copy_from_slice(secret_bytes);
                return Ok(LocalIdentity::from_secret(arr));
            }
        }
    }
    let identity = LocalIdentity::generate();
    let secret = identity.secret_bytes().to_vec();
    let pubkey = identity.public_key_bytes().to_vec();
    let now = iso8601_utc_now();
    let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
    values.insert("key_id".to_string(), TypedValue::Text("local".to_string()));
    values.insert("secret_key".to_string(), TypedValue::Blob(secret));
    values.insert("public_key".to_string(), TypedValue::Blob(pubkey));
    values.insert("created_at".to_string(), TypedValue::Text(now));
    storage
        .row_store()
        .upsert(FED_IDENTITY_TABLE, values, &["key_id".to_string()])
        .map_err(|e| SyncError::TransportFailure { detail: e.to_string() })?;
    Ok(identity)
}
