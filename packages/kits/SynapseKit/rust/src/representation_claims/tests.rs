// codechi:test rit
//! Unit tests of the consumer-claims ledger.

use super::*;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration};

fn make_claims() -> VectorRepresentationClaims {
    let config =
        EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory);
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(config));
    storage
        .migrate(&VectorRepresentationClaims::schema_declaration())
        .expect("migrate claims schema");
    VectorRepresentationClaims::new(storage)
}

const NOW: i64 = 1_700_000_000_000;

#[test]
fn ledger_tracks_shared_and_exclusive_ownership() {
    let claims = make_claims();
    let key = VectorRepresentationKey::new("minilm-v6", "1.0.0", 1);

    // Unclaimed at first — never treated as exclusive.
    assert!(claims.is_unclaimed(&key).unwrap());
    assert!(!claims.is_exclusive("corpus", &key).unwrap());

    // One claimant → exclusive.
    claims.register_claim("corpus", &key, NOW).unwrap();
    assert!(claims.is_exclusive("corpus", &key).unwrap());
    assert_eq!(claims.claimants(&key).unwrap(), vec!["corpus"]);

    // Two claimants → shared: NEITHER is exclusive.
    claims.register_claim("glk-encode", &key, NOW).unwrap();
    assert!(!claims.is_exclusive("corpus", &key).unwrap());
    assert!(!claims.is_exclusive("glk-encode", &key).unwrap());
    assert_eq!(
        claims.claimants(&key).unwrap(),
        vec!["corpus", "glk-encode"]
    );

    // Releasing one claim restores the other's exclusivity.
    claims.release_claim("corpus", &key).unwrap();
    assert!(claims.is_exclusive("glk-encode", &key).unwrap());

    // Releasing the last claim leaves the key unclaimed.
    claims.release_claim("glk-encode", &key).unwrap();
    assert!(claims.is_unclaimed(&key).unwrap());
}

#[test]
fn ledger_enumerates_and_bulk_releases_per_consumer() {
    let claims = make_claims();
    let binary = VectorRepresentationKey::new("corpus-deterministic-v1", "1.0.0", 0);
    let float = VectorRepresentationKey::new("corpus-deterministic-v1", "1.0.0", 1);
    let shared = VectorRepresentationKey::new("minilm-v6", "1.0.0", 1);

    claims.register_claim("corpus", &binary, NOW).unwrap();
    claims.register_claim("corpus", &float, NOW).unwrap();
    claims.register_claim("corpus", &shared, NOW).unwrap();
    claims.register_claim("glk-encode", &shared, NOW).unwrap();

    let mut expected = vec![binary.clone(), float.clone(), shared.clone()];
    expected.sort();
    assert_eq!(claims.claims("corpus").unwrap(), expected);

    // Index teardown: the corpus releases everything it claims; the
    // shared key stays claimed by the retained lane.
    claims.release_all_claims("corpus").unwrap();
    assert!(claims.claims("corpus").unwrap().is_empty());
    assert_eq!(claims.claimants(&shared).unwrap(), vec!["glk-encode"]);
    assert!(claims.is_unclaimed(&binary).unwrap());
}

#[test]
fn claims_skip_out_of_range_vector_indices() {
    let claims = make_claims();
    for index in [-1_i64, 4_294_967_301, 7] {
        let values = BTreeMap::from([
            ("model_id".to_string(), TypedValue::Text("model".into())),
            ("model_version".to_string(), TypedValue::Text("1".into())),
            ("vector_index".to_string(), TypedValue::Int(index)),
            ("consumer".to_string(), TypedValue::Text("corpus".into())),
            ("claimed_at".to_string(), TypedValue::Timestamp(NOW)),
        ]);
        claims.storage.row_store().insert("vector_rep_claims", values).unwrap();
    }
    assert_eq!(
        claims.claims("corpus").unwrap(),
        vec![VectorRepresentationKey::new("model", "1", 7)]
    );
}

#[test]
fn register_claim_is_idempotent() {
    let claims = make_claims();
    let key = VectorRepresentationKey::new("model", "1.0.0", 0);
    claims.register_claim("corpus", &key, NOW).unwrap();
    claims.register_claim("corpus", &key, NOW + 1).unwrap();
    assert_eq!(claims.claimants(&key).unwrap(), vec!["corpus"]);
}
