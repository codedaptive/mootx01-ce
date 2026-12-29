// codechi:test rit
use std::sync::Arc;
use persistence_kit::{inmemory::InMemoryStorage, Storage};
use convergence_kit::{verify_signature, LocalIdentity};
use uuid::Uuid;

#[test]
fn local_identity_matches_rfc8032_test1_vector() {
    let secret = [
        0x9d, 0x61, 0xb1, 0x9d, 0xef, 0xfd, 0x5a, 0x60, 0xba, 0x84, 0x4a, 0xf4, 0x92, 0xec, 0x2c, 0xc4,
        0x44, 0x49, 0xc5, 0x69, 0x7b, 0x32, 0x69, 0x19, 0x70, 0x3b, 0xac, 0x03, 0x1c, 0xae, 0x7f, 0x60,
    ];
    let public = [
        0xd7, 0x5a, 0x98, 0x01, 0x82, 0xb1, 0x0a, 0xb7, 0xd5, 0x4b, 0xfe, 0xd3, 0xc9, 0x64, 0x07, 0x3a,
        0x0e, 0xe1, 0x72, 0xf3, 0xda, 0xa6, 0x23, 0x25, 0xaf, 0x02, 0x1a, 0x68, 0xf7, 0x07, 0x51, 0x1a,
    ];
    let signature = [
        0xe5, 0x56, 0x43, 0x00, 0xc3, 0x60, 0xac, 0x72, 0x90, 0x86, 0xe2, 0xcc, 0x80, 0x6e, 0x82, 0x8a,
        0x84, 0x87, 0x7f, 0x1e, 0xb8, 0xe5, 0xd9, 0x74, 0xd8, 0x73, 0xe0, 0x65, 0x22, 0x49, 0x01, 0x55,
        0x5f, 0xb8, 0x82, 0x15, 0x90, 0xa3, 0x3b, 0xac, 0xc6, 0x1e, 0x39, 0x70, 0x1c, 0xf9, 0xb4, 0x6b,
        0xd2, 0x5b, 0xf5, 0xf0, 0x59, 0x5b, 0xbe, 0x24, 0x65, 0x51, 0x41, 0x43, 0x8e, 0x7a, 0x10, 0x0b,
    ];
    let identity = LocalIdentity::from_secret(secret);
    assert_eq!(identity.public_key_bytes(), public);
    assert_eq!(identity.sign(b""), signature);
    assert!(verify_signature(&signature, b"", &public));
}

#[test]
fn local_identity_signs_and_verifies() {
    let id = LocalIdentity::generate();
    let data = b"hello world";
    let signature = id.sign(data);
    let pk = id.public_key_bytes();
    assert!(verify_signature(&signature, data, &pk));
    // Tampered data fails.
    assert!(!verify_signature(&signature, b"goodbye world", &pk));
}

#[test]
fn local_identity_roundtrips_through_secret_bytes() {
    let id = LocalIdentity::generate();
    let secret = id.secret_bytes();
    let restored = LocalIdentity::from_secret(secret);
    assert_eq!(id.public_key_bytes(), restored.public_key_bytes());

    let data = b"sanity check";
    let sig = id.sign(data);
    assert!(verify_signature(&sig, data, &restored.public_key_bytes()));
}

// ── Ed25519 identity persistence tests ──────────────────────────────────

/// Helper: open a fresh InMemoryStorage with the minimal app schema.
/// load_or_mint_identity calls ensure_fed_sync_meta_table internally;
/// it does NOT require the caller to pre-warm the federation schema.
fn make_identity_storage() -> Arc<dyn Storage> {
    use persistence_kit::{ColumnDeclaration, ColumnType, SchemaDeclaration, TableDeclaration};
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let schema = SchemaDeclaration::new(
        "identity-test-kit",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![ColumnDeclaration::new("id", ColumnType::Uuid)],
            vec!["id".to_string()],
        )],
    );
    storage.open(&schema).expect("open identity test schema");
    storage
}

#[test]
fn identity_persists_across_restart() {
    use convergence_kit::load_or_mint_identity;

    // Simulated estate storage (same Arc — represents same on-disk file after restart).
    let storage = make_identity_storage();

    // First call mints and persists a fresh identity.
    let id1 = load_or_mint_identity(storage.as_ref())
        .expect("load_or_mint_identity first call");
    let pub1 = id1.public_key_bytes();

    // Second call on the same storage must restore the identical keypair (I-8).
    let id2 = load_or_mint_identity(storage.as_ref())
        .expect("load_or_mint_identity second call");
    let pub2 = id2.public_key_bytes();

    assert_eq!(
        pub1, pub2,
        "public key must be identical across restarts for the same estate (I-8)"
    );

    // The restored identity must produce signatures verifiable under the original key.
    let data = b"federation payload";
    let sig = id2.sign(data);
    assert!(
        verify_signature(&sig, data, &pub1),
        "signature from restored identity must verify under original public key"
    );
}

#[test]
fn distinct_estates_get_distinct_identities() {
    use convergence_kit::load_or_mint_identity;

    // Two distinct storages represent two distinct estates.
    let storage_a = make_identity_storage();
    let storage_b = make_identity_storage();

    let id_a = load_or_mint_identity(storage_a.as_ref())
        .expect("load_or_mint for estate A");
    let id_b = load_or_mint_identity(storage_b.as_ref())
        .expect("load_or_mint for estate B");

    // Ed25519 keygen is random — two distinct estates must not share a keypair.
    assert_ne!(
        id_a.public_key_bytes(),
        id_b.public_key_bytes(),
        "distinct estates must produce distinct Ed25519 identities"
    );
}

#[test]
fn load_or_mint_identity_reports_schema_refusals() {
    use convergence_kit::{fed_sync_schema_declaration, load_or_mint_identity, SyncError};
    use persistence_kit::SchemaDeclaration;

    let rows = [("older", 7), ("newer", 9)];
    let mut failed = Vec::new();
    for (label, version) in rows {
        let result = std::panic::catch_unwind(|| {
            let storage = InMemoryStorage::with_estate(Uuid::new_v4());
            let current = fed_sync_schema_declaration();
            let tables = current.tables.into_iter()
                .filter(|table| version != 7 || table.name != "_fed_outbound_fence")
                .collect();
            let schema = SchemaDeclaration::new(current.kit_id, version, tables);
            storage.migrate(&schema).expect("prepare schema");
            let error = match load_or_mint_identity(&storage) {
                Err(error) => error,
                Ok(_) => panic!("{label}: expected schema refusal"),
            };
            match (version, error) {
                (7, SyncError::SchemaUpgradeRequired { detail }) => assert_eq!(
                    detail,
                    "ensure _fed_sync_meta: frozen schema requires migration: ConvergenceKitFederation; run mootx01 upgrade",
                    "{label}"
                ),
                (9, SyncError::SchemaNewerThanBuild { detail }) => {
                    assert_eq!(detail, "ensure _fed_sync_meta: schema mismatch: expected v8, got v9", "{label}");
                    assert!(!detail.contains("mootx01 upgrade"), "{label}");
                }
                (_, error) => panic!("{label}: unexpected error: {error:?}"),
            }
        });
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
