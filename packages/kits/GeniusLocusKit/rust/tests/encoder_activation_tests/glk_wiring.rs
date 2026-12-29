// codechi:test rit
// GLK substore wiring: the read-preserving wire keeps stale receipts and the
// query tiers, and a real model directory registers the rerank stage.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use genius_locus_kit::EstateCoordinator;
use persistence_kit::{storage::Storage, TypedValue};

use super::support::{open_one_with_store, FixedDirectoryResolver, NOW};

fn rows(storage: &Arc<dyn Storage>, table: &str) -> Vec<BTreeMap<String, TypedValue>> {
    storage.row_store().query(table, None, &[], None, None)
        .unwrap_or_else(|error| panic!("read {table}: {error:?}"))
        .into_iter()
        .map(|row| row.values)
        .collect()
}

#[test]
fn readonly_glk_wiring_preserves_stale_receipts_and_keeps_query_tiers() {
    use corpus_kit_providers::default_ensemble;
    use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
    use persistence_kit::inmemory::InMemoryStorage;
    use uuid::Uuid;

    let (mut coord, handle, _drawer) = open_one_with_store();
    let backing: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    EstateFormatStore::new(Arc::clone(&backing))
        .stamp(EstateFormatVersion::CURRENT, NOW)
        .expect("current format");
    coord.wire_glk_substores(&handle, Arc::clone(&backing), default_ensemble(), NOW)
        .expect("live preparation");
    assert!(coord.corpus_handle(&handle).expect("live corpus")
        .run_provider_train_duty(NOW).expect("run provider training"));

    let mut configuration = BTreeMap::new();
    configuration.insert("singleton_id".to_string(), TypedValue::Int(1));
    configuration.insert("generation_token".to_string(), TypedValue::Text("stale-ri-fingerprint".to_string()));
    configuration.insert("updated_at".to_string(), TypedValue::Timestamp(17));
    backing.row_store().upsert("corpus_provider_configuration", configuration, &["singleton_id".to_string()])
        .expect("stale configuration");
    for mut claim in rows(&backing, "vector_rep_claims") {
        claim.insert("claimed_at".to_string(), TypedValue::Timestamp(19));
        backing.row_store().upsert("vector_rep_claims", claim, &[
            "model_id".to_string(), "model_version".to_string(),
            "vector_index".to_string(), "consumer".to_string(),
        ]).expect("stale claim");
    }
    let expected_configuration = rows(&backing, "corpus_provider_configuration");
    let expected_claims = rows(&backing, "vector_rep_claims");
    assert!(!expected_claims.is_empty(), "provider training must create vector claims");

    coord.wire_glk_substores_readonly(&handle, Arc::clone(&backing), default_ensemble(), NOW + 1_000)
        .expect("read-preserving wire");
    assert!(coord.has_corpus(&handle), "readonly wire keeps the corpus query tier");
    assert!(coord.has_vector_store(&handle), "readonly wire keeps the vector/strict source tier");
    assert_eq!(rows(&backing, "corpus_provider_configuration"), expected_configuration,
        "readonly wire must not reconcile a stale provider receipt");
    assert_eq!(rows(&backing, "vector_rep_claims"), expected_claims,
        "readonly wire must not refresh claim timestamps");
}

/// When a real Arctic CoreML model directory is available, the rerank stage is
/// registered after activation seeds and activates the encoder.
///
/// Requires `MOOT_ENCODER_MODEL_DIR` set to a directory containing the Arctic
/// vocab file and weights. Run with `--features encoder` to compile the
/// model-loading path.
///
/// The estate must be wired through `wire_glk_substores` so the VectorStore
/// is registered before `apply_provisioned_embedding_provider` runs.
/// `activate_span_encoder` only registers the rerank stage when a VectorStore
/// is present — without the wire step the assertion would always fail even
/// when the real model loads. Mirrors Swift `kit.provision()`.
#[test]
#[ignore = "needs MOOT_ENCODER_MODEL_DIR and --features encoder"]
fn real_model_registers_the_rerank_stage() {
    use corpus_kit_providers::default_ensemble;
    use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
    use persistence_kit::inmemory::InMemoryStorage;
    use uuid::Uuid;

    let dir = std::env::var("MOOT_ENCODER_MODEL_DIR")
        .expect("MOOT_ENCODER_MODEL_DIR must point at the Arctic model directory");
    let (mut coord, handle, _store) = open_one_with_store();
    coord.set_model_directory_resolver(Box::new(FixedDirectoryResolver(PathBuf::from(&dir))));
    coord
        .provision_embedding_provider(&handle, EstateCoordinator::ENCODER_PROVIDER_ID)
        .expect("provision");
    // Wire GLK substores so the VectorStore is registered before
    // apply_provisioned_embedding_provider runs (called inside wire_glk_substores).
    // A fresh InMemoryStorage stamped at the current estate format mirrors the
    // wire_inmemory_semantic_recall pattern in AriaMcpKit/rust/src/estate_registry.rs.
    let backing: Arc<dyn persistence_kit::storage::Storage> =
        Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    EstateFormatStore::new(Arc::clone(&backing))
        .stamp(EstateFormatVersion::CURRENT, NOW)
        .expect("format stamp must succeed");
    coord
        .wire_glk_substores(&handle, backing, default_ensemble(), NOW)
        .expect("wire_glk_substores must succeed");
    assert!(
        coord.is_span_rerank_registered(&handle),
        "rerank stage must be registered when a real model directory is provided"
    );
}
