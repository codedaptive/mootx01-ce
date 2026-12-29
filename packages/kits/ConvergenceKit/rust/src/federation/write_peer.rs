use super::*;

// ─── paired-peer persistence (_fed_peers) ────────────────────────────────

/// Derive a deterministic UUID from the first 16 bytes of an Ed25519 public key.
///
/// Used as the `peer_id` primary key in `_fed_peers` for upsert deduplication:
/// re-pairing with the same public key overwrites the previous row rather than
/// inserting a duplicate. The UUID is derived purely from the key's high-entropy
/// prefix; no randomness is introduced.
fn peer_uuid_from_pubkey(public_key: &[u8; PUBLIC_KEY_LENGTH]) -> String {
    // SAFETY: PUBLIC_KEY_LENGTH == 32 ≥ 16; prefix slice is always 16 bytes.
    let b = &public_key[..16];
    let mut uuid_bytes = [0u8; 16];
    uuid_bytes.copy_from_slice(b);
    Uuid::from_bytes(uuid_bytes).to_string()
}

/// Persist one paired peer to `_fed_peers` (upsert by `peer_id`).
///
/// Called by `pair()` once verification passes and before the peer is
/// registered in memory; an error here fails the pairing. `reload_peers` only reads
/// rows; it never writes them.
pub(super) fn write_peer(
    row_store: &Arc<dyn RowStore>,
    public_key: &[u8; PUBLIC_KEY_LENGTH],
    family: crate::pairing::HyperplaneFamilySpec,
) -> Result<(), String> {
    let peer_id = peer_uuid_from_pubkey(public_key);
    let now = iso8601_utc_now();
    let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
    values.insert("peer_id".to_string(), TypedValue::Text(peer_id));
    values.insert("public_key".to_string(), TypedValue::Blob(public_key.to_vec()));
    // family_seed: u64 stored as INT64 via bit-cast.
    values.insert(
        "family_seed".to_string(),
        TypedValue::Int(i64::from_ne_bytes(family.seed.to_ne_bytes())),
    );
    values.insert(
        "family_dimension".to_string(),
        TypedValue::Int(i64::from(family.dimension)),
    );
    values.insert("paired_at".to_string(), TypedValue::Text(now));
    row_store
        .upsert(FED_PEERS_TABLE, values, &["peer_id".to_string()])
        .map(|_| ())
        .map_err(|e| e.to_string())
}
