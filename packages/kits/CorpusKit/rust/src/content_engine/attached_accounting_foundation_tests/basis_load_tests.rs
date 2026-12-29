// codechi:test rit
// basis_load_tests.rs: the basis load through caller rows, real providers.

use crate::basis_store::{BasisStore, PersistedBasis};
use crate::TrainableEmbeddingBasis;
use persistence_kit::{StorageRow, TypedValue};
use std::collections::BTreeMap;
use std::sync::Arc;
use super::accounting_values::{blob, int, text};
use super::probed_storage::with_probe;
use super::provider_fixtures::basis_trained;
use super::real_provider::fresh_ri;
use super::storage_fixtures::{full_storage, in_transaction};
use super::test_constants::{BLOB_MODEL, DOCUMENT_COUNT, MODEL_VERSION, NOW_MILLIS, SPLIT_MODEL};

#[test]
fn basis_load_uses_caller_rows_and_preserves_malformed() {
    let root = full_storage();
    let basis_provider = basis_trained(fresh_ri());
    let basis_bytes = basis_provider.serialize_basis();
    let stored = PersistedBasis {
        model_id: SPLIT_MODEL.to_string(),
        model_version: MODEL_VERSION.to_string(),
        basis: basis_bytes,
        trained_at_secs: NOW_MILLIS / 1000,
        trained_chunk_count: DOCUMENT_COUNT,
    };
    // A 4096-byte part ceiling splits the trained RandomIndexing basis into several rows.
    assert!(stored.basis.len() > 4096, "the real basis spans several parts");
    BasisStore::with_chunk_limit(Arc::clone(&root), 4096)
        .upsert(&stored)
        .expect("multi-part basis");

    let (probed, probe) = with_probe(&root);
    let basis = BasisStore::new(Arc::clone(&probed));
    probe.refuse_all_reads(true);
    let via_caller = in_transaction(&probed, |rows| {
        basis.load_from(SPLIT_MODEL, MODEL_VERSION, rows)
    });
    assert_eq!(via_caller, Ok(Some(stored.clone())), "parts reassembled through caller rows");
    let opened_before = probe.transaction_count();
    let via_public = basis.load(SPLIT_MODEL, MODEL_VERSION);
    probe.refuse_all_reads(false);
    assert_eq!(via_public, Ok(Some(stored.clone())), "public load reads inside a transaction");
    assert_eq!(
        probe.transaction_count(),
        opened_before + 1,
        "public load opens exactly one transaction"
    );
    assert_eq!(
        in_transaction(&probed, |rows| basis.load_from(BLOB_MODEL, MODEL_VERSION, rows)),
        Ok(None),
        "absent basis reads as none"
    );

    // Malformed rows through the root handle: a malformed trained_at, or a malformed basis on a later part.
    let part = |index: i64, bytes: TypedValue, trained_at: TypedValue| {
        StorageRow::new(BTreeMap::from([
            ("model_id".to_string(), text(SPLIT_MODEL)),
            ("model_version".to_string(), text(MODEL_VERSION)),
            ("part_index".to_string(), int(index)),
            ("basis".to_string(), bytes),
            ("trained_at".to_string(), trained_at),
            ("trained_chunk_count".to_string(), int(DOCUMENT_COUNT as i64)),
        ]))
    };
    let root_rows = probed.row_store();
    probe.serve(
        "corpus_provider_basis",
        vec![part(0, blob(&[1, 2, 3]), text("not-a-timestamp"))],
    );
    assert_eq!(
        basis.load_from(SPLIT_MODEL, MODEL_VERSION, &root_rows),
        Ok(None),
        "malformed trained_at reads as no basis"
    );
    probe.serve(
        "corpus_provider_basis",
        vec![
            part(0, blob(&[1]), TypedValue::Timestamp(NOW_MILLIS)),
            part(1, TypedValue::Null, TypedValue::Timestamp(NOW_MILLIS)),
        ],
    );
    assert_eq!(
        basis.load_from(SPLIT_MODEL, MODEL_VERSION, &root_rows),
        Ok(None),
        "malformed basis on a later part reads as no basis"
    );
    probe.stop_serving();

    in_transaction(&root, |rows| basis.delete_all_into(rows)).expect("delete basis");
    assert_eq!(basis.load(SPLIT_MODEL, MODEL_VERSION), Ok(None), "delete clears the basis");
}
