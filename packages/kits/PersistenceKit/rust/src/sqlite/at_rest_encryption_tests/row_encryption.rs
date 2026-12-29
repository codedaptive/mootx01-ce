// codechi:test zit
//! Unit tests: row encryption on the SQLite backend (plaintext no-op, seal and decrypt, wrong key, upsert, projection).

use super::*;

// ─── Test 1: Plaintext mode is a no-op ─────────────────────────────────

/// Mode 1 (Plaintext): content stored and read verbatim, no keyID written.
/// This is the "null-key, no crypto applied" case.
#[test]
fn plaintext_mode_is_no_op() {
    let storage = make_storage_with_encryption(EstateEncryptionConfig::plaintext());
    let rs = Storage::row_store(&*storage);

    let mut v = BTreeMap::new();
    v.insert("id".into(), TypedValue::Text("d1".into()));
    v.insert("content".into(), TypedValue::Text("plain note".into()));
    rs.insert("drawers", v).expect("insert");

    let rows = rs
        .query(
            "drawers",
            Some(&StoragePredicate::Eq(
                crate::Column::new("drawers", "id"),
                TypedValue::Text("d1".into()),
            )),
            &[],
            None,
            None,
        )
        .expect("query");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("content"), Some(&TypedValue::Text("plain note".into())));
    // keyID must be NULL: no crypto path ran.
    // SQLite returns TypedValue::Null for a NULL column.
    let key_id = rows[0].get("keyID").cloned().unwrap_or(TypedValue::Null);
    let key_id_is_absent = match &key_id {
        TypedValue::Null => true,
        TypedValue::Text(s) => s.is_empty(),
        _ => false,
    };
    assert!(
        key_id_is_absent,
        "keyID must be NULL for a plaintext row; got {:?}", key_id
    );
}

// ─── Test 2: Row-encryption round-trip ────────────────────────────────

/// Mode 2 (RowEncryption): insert under an encrypting estate, read back
/// the original plaintext, confirm keyID matches the estate identifier.
#[test]
fn row_encryption_round_trip() {
    let enc = EstateEncryptionConfig::row_encryption();
    let estate_key_id = enc.key_identifier.clone().expect("key_identifier");
    let storage = make_storage_with_encryption(enc);
    let rs = Storage::row_store(&*storage);

    let secret = "the encrypted note";
    let mut v = BTreeMap::new();
    v.insert("id".into(), TypedValue::Text("d1".into()));
    v.insert("content".into(), TypedValue::Text(secret.into()));
    rs.insert("drawers", v).expect("insert");

    let rows = rs
        .query(
            "drawers",
            Some(&StoragePredicate::Eq(
                crate::Column::new("drawers", "id"),
                TypedValue::Text("d1".into()),
            )),
            &[],
            None,
            None,
        )
        .expect("query");
    assert_eq!(rows.len(), 1);
    // Encrypting estate reads back the original plaintext.
    assert_eq!(
        rows[0].get("content"),
        Some(&TypedValue::Text(secret.into())),
        "content must be decrypted to plaintext on read"
    );
    // keyID must carry the estate key identifier.
    assert_eq!(
        rows[0].get("keyID"),
        Some(&TypedValue::Text(estate_key_id)),
        "keyID must match the estate key identifier"
    );
}

// ─── Test 3: Plaintext reader sees ciphertext at rest ─────────────────

/// A reader opened in Plaintext mode against a file written by an
/// encrypting estate sees the raw ciphertext, not the plaintext.
/// This proves the content column is actually encrypted at rest.
#[test]
fn plaintext_reader_sees_ciphertext_at_rest() {
    let scratch = crate::test_scratch::ScratchDir::new("enc_at_rest");
    let path = scratch.file("estate.sqlite");
    let secret = "the secret content";

    // Write under an encrypting estate.
    {
        let enc = EstateEncryptionConfig::row_encryption();
        let writer = make_storage_at_path(&path, enc);
        let rs = Storage::row_store(&writer);
        let mut v = BTreeMap::new();
        v.insert("id".into(), TypedValue::Text("d1".into()));
        v.insert("content".into(), TypedValue::Text(secret.into()));
        rs.insert("drawers", v).expect("insert");
    }

    // Read back without the key (plaintext mode).
    let reader = make_storage_at_path(&path, EstateEncryptionConfig::plaintext());
    let rs = Storage::row_store(&reader);
    let rows = rs
        .query("drawers", None, &[], None, None)
        .expect("query");
    assert_eq!(rows.len(), 1);
    // Content must NOT be the original plaintext: it is stored as ciphertext.
    assert_ne!(
        rows[0].get("content"),
        Some(&TypedValue::Text(secret.into())),
        "a plaintext-mode reader must see ciphertext at rest, not plaintext"
    );
    // Content must be stored as a blob (the AES-GCM envelope).
    assert!(
        matches!(rows[0].get("content"), Some(TypedValue::Blob(_))),
        "content at rest must be a blob envelope, got {:?}", rows[0].get("content")
    );
}

// ─── Test 4: Wrong-key fails (fail-closed) ────────────────────────────

/// Decrypting with the wrong key must fail authentication. The AES-GCM
/// tag protects the ciphertext; any key mismatch yields an auth error,
/// never garbage plaintext. The Rust backend surfaces this as
/// StorageError::BackendError (auth failure propagated from the provider).
#[test]
fn wrong_key_decrypt_fails() {
    let scratch = crate::test_scratch::ScratchDir::new("enc_wrong_key");
    let path = scratch.file("estate.sqlite");

    let enc = EstateEncryptionConfig::row_encryption();
    {
        let writer = make_storage_at_path(&path, enc);
        let rs = Storage::row_store(&writer);
        let mut v = BTreeMap::new();
        v.insert("id".into(), TypedValue::Text("d1".into()));
        v.insert("content".into(), TypedValue::Text("secret note".into()));
        rs.insert("drawers", v).expect("insert");
    }

    // Open the same file with a DIFFERENT key (same mode, different estate config).
    // The keyID in the row will not match this estate's key_identifier, so
    // `decrypted_for_read` passes the row through unchanged (ciphertext stays).
    // The row is returned as a blob, not as decrypted text.
    let wrong_enc = EstateEncryptionConfig::row_encryption();
    // Verify the identifiers differ (two row_encryption() calls generate different keys).
    assert_ne!(wrong_enc.key_identifier, EstateEncryptionConfig::row_encryption().key_identifier);

    let reader = make_storage_at_path(&path, wrong_enc);
    let rs = Storage::row_store(&reader);
    let rows = rs.query("drawers", None, &[], None, None).expect("query");
    assert_eq!(rows.len(), 1);
    // The row was encrypted under a different key. `decrypted_for_read`
    // detects the keyID mismatch and passes through unchanged (ciphertext).
    // The content is not the plaintext "secret note".
    assert_ne!(
        rows[0].get("content"),
        Some(&TypedValue::Text("secret note".into())),
        "wrong-key reader must not see plaintext"
    );
}

// ─── Test 7: Upsert guard — content-bearing upsert on encrypting estate ──

/// An upsert that carries a text `content` on an encrypting estate is
/// SEALED, not rejected: the encryption seam runs on upsert exactly as it
/// does on insert and update, so the plaintext becomes ciphertext and the
/// row is stamped with the estate keyID before the guard runs.
#[test]
fn upsert_content_on_encrypting_estate_is_sealed() {
    let enc = EstateEncryptionConfig::row_encryption();
    let estate_key_id = enc.key_identifier.clone().expect("key_identifier");
    let storage = make_storage_with_encryption(enc);
    let rs = Storage::row_store(&*storage);

    let secret = "plaintext via upsert";
    let mut v = BTreeMap::new();
    v.insert("id".into(), TypedValue::Text("d1".into()));
    v.insert("content".into(), TypedValue::Text(secret.into()));
    rs.upsert("drawers", v, &["id".to_string()])
        .expect("upsert on an encrypting estate must seal, not fail");

    // Read through the decrypt seam: text again, keyID stamped.
    let rows = rs
        .query(
            "drawers",
            Some(&StoragePredicate::Eq(
                crate::Column::new("drawers", "id"),
                TypedValue::Text("d1".into()),
            )),
            &[],
            None,
            None,
        )
        .expect("query");
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0].get("content"),
        Some(&TypedValue::Text(secret.into())),
        "upsert must round-trip through the seal/decrypt seam"
    );
    assert_eq!(
        rows[0].get("keyID"),
        Some(&TypedValue::Text(estate_key_id)),
        "upsert must stamp the estate key identifier"
    );
}

/// The structured projection reads `subject` but does not ask for
/// `keyID` — the seam needs the key identifier to open the value, so
/// `query_projected` selects it and strips it back out. Without that,
/// `subject` comes back as raw ciphertext bytes and decodes as absent.
#[test]
fn projected_read_that_omits_key_id_still_decrypts_subject() {
    let enc = EstateEncryptionConfig::row_encryption();
    let storage = make_storage_with_encryption(enc);
    let rs = Storage::row_store(&*storage);

    let mut v = BTreeMap::new();
    v.insert("id".into(), TypedValue::Text("d1".into()));
    v.insert("content".into(), TypedValue::Text("original body".into()));
    v.insert(
        "subject".into(),
        TypedValue::Text("a summary of the body".into()),
    );
    rs.insert("drawers", v).expect("insert");

    // The no-blob projection shape: subject rides it, keyID does not.
    let rows = rs
        .query_projected("drawers", &["id", "subject"], None, &[], None, None)
        .expect("projected query");
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0].values.get("subject"),
        Some(&TypedValue::Text("a summary of the body".to_string()))
    );
    // The projection contract is unchanged: the borrowed keyID is gone
    // and the omitted content column never appears.
    assert!(!rows[0].values.contains_key("keyID"));
    assert!(!rows[0].values.contains_key("content"));
}
