// codechi:test zit
// public_default_semantics_tests.rs: the public counts and basis paths keep their default semantics.

use crate::basis_store::BasisStore;
use crate::corpus_provider_counts_store::{CorpusProviderCountsStore, INVALIDATED_COUNTS_SENTINEL};
use crate::TrainableEmbeddingBasis;
use std::sync::Arc;
use super::provider_fixtures::{
    basis_trained, counted, overwrite_counts_blob, persist, persist_basis,
};
use super::real_provider::{fresh_lsa, fresh_ri};
use super::storage_fixtures::full_storage;
use super::test_constants::{BLOB_MODEL, MODEL_VERSION, SPLIT_MODEL};

#[test]
fn public_default_semantics_preserved() {
    let storage = full_storage();
    let ri = counted(fresh_ri());
    persist(&storage, &ri);
    let basis_provider = basis_trained(fresh_ri());
    persist_basis(&storage, &basis_provider);
    let counts = CorpusProviderCountsStore::new(Arc::clone(&storage));
    let basis = BasisStore::new(Arc::clone(&storage));

    let mut restored = fresh_ri();
    assert_eq!(
        counts.restore_counts_into(&mut restored, SPLIT_MODEL, MODEL_VERSION),
        Ok(true),
        "public restore of a stored row"
    );
    assert_eq!(restored.serialize_counts(), ri.serialize_counts());
    assert_eq!(
        basis.load(SPLIT_MODEL, MODEL_VERSION).expect("public basis load").map(|b| b.basis),
        Some(basis_provider.serialize_basis()),
    );

    overwrite_counts_blob(&counts, SPLIT_MODEL, INVALIDATED_COUNTS_SENTINEL.to_vec());
    let mut sentinel = fresh_ri();
    assert_eq!(
        counts.restore_counts_into(&mut sentinel, SPLIT_MODEL, MODEL_VERSION),
        Ok(false),
        "public sentinel is a miss"
    );
    let mut absent = fresh_lsa();
    assert_eq!(
        counts.restore_counts_into(&mut absent, BLOB_MODEL, MODEL_VERSION),
        Ok(false),
        "public absent row is a miss"
    );

    counts.delete_all().expect("public counts delete");
    assert_eq!(counts.load(SPLIT_MODEL, MODEL_VERSION), Ok(None));
    assert!(counts.load_term_payloads(SPLIT_MODEL).expect("payloads").is_empty());
    basis.delete_all().expect("public basis delete");
    assert_eq!(basis.load(SPLIT_MODEL, MODEL_VERSION), Ok(None));
}
