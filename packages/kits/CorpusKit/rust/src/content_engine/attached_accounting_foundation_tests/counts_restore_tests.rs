// codechi:test rit
// counts_restore_tests.rs: the counts restore through caller rows, real providers.

use crate::corpus_provider_counts_store::{
    CorpusProviderCountsStore, PersistedCounts, INVALIDATED_COUNTS_SENTINEL,
};
use crate::error::CorpusKitError;
use crate::TrainableEmbeddingBasis;
use corpus_kit_providers::BASIS_FORMAT_VERSION;
use persistence_kit::{StoragePredicate, StorageRow, TypedValue};
use std::collections::BTreeMap;
use std::sync::Arc;
use super::accounting_values::{int, text};
use super::caller_read_assertions::{
    assert_caller_reads_agree, assert_caller_restore_reproduces, assert_miss,
};
use super::probed_storage::with_probe;
use super::provider_fixtures::{counted, overwrite_counts_blob, persist};
use super::real_provider::{fresh_lsa, fresh_ri};
use super::storage_fixtures::{full_storage, in_transaction};
use super::test_constants::{DOCUMENT_COUNT, MODEL_VERSION, NOW_MILLIS, SPLIT_MODEL};

#[test]
fn counts_restore_uses_caller_rows_v4_v3_blob() {
    let root = full_storage();
    let ri = counted(fresh_ri());
    persist(&root, &ri);
    let (probed, probe) = with_probe(&root);
    let counts = CorpusProviderCountsStore::new(Arc::clone(&probed));
    let writes = probed.row_store();

    // Membership: the document and vocabulary anchors are the provider's own.
    let anchors = counts
        .load(SPLIT_MODEL, MODEL_VERSION)
        .expect("counts row")
        .expect("persisted row");
    assert_eq!(anchors.document_count, ri.doc_count(), "document anchor persisted");
    assert_eq!(
        anchors.vocab_size,
        ri.counts_vocabulary_size(),
        "vocabulary anchor persisted"
    );

    // v4: header plus one term row per term, through the dictionary and payload tables.
    assert!(
        !counts.load_term_payloads(SPLIT_MODEL).expect("v4 payloads").is_empty(),
        "v4 layer: term rows written"
    );
    assert_caller_restore_reproduces(&probed, &probe, &counts, &ri);
    assert_caller_reads_agree(&probed, &probe, &counts, &ri);

    // v3: no v4 payload, the text-keyed vocabulary carries the terms.
    let terms = ri.decompose_counts().expect("RandomIndexing decomposes").1;
    counts
        .delete_term_payloads_into(SPLIT_MODEL, &writes)
        .expect("drop v4 payload");
    counts
        .replace_vocab_into(SPLIT_MODEL, MODEL_VERSION, &terms, &writes)
        .expect("write v3 vocabulary");
    assert!(
        counts.load_term_payloads(SPLIT_MODEL).expect("v4 after drop").is_empty(),
        "v3 layer: no v4 payload"
    );
    assert_caller_restore_reproduces(&probed, &probe, &counts, &ri);
    assert_caller_reads_agree(&probed, &probe, &counts, &ri);

    // Blob: no term rows of either kind, the whole counts state in one blob.
    counts
        .upsert(&PersistedCounts {
            model_id: SPLIT_MODEL.to_string(),
            model_version: MODEL_VERSION.to_string(),
            counts: ri.serialize_counts(),
            document_count: ri.doc_count(),
            vocab_size: ri.counts_vocabulary_size(),
            updated_at_millis: NOW_MILLIS,
        })
        .expect("write blob counts");
    counts
        .delete_vocab_into(SPLIT_MODEL, MODEL_VERSION, &writes)
        .expect("drop v3 vocabulary");
    assert!(
        counts.load_vocab(SPLIT_MODEL, MODEL_VERSION).expect("vocab after drop").is_empty(),
        "blob layer: no vocabulary rows"
    );
    assert_caller_restore_reproduces(&probed, &probe, &counts, &ri);
    assert_caller_reads_agree(&probed, &probe, &counts, &ri);

    // LSA: a single blob, persisted through the ordinary path.
    let lsa = counted(fresh_lsa());
    assert!(lsa.decompose_counts().is_none(), "LSA counts are one blob");
    persist(&root, &lsa);
    assert_caller_restore_reproduces(&probed, &probe, &counts, &lsa);
    assert_caller_reads_agree(&probed, &probe, &counts, &lsa);
}

#[test]
fn counts_restore_sentinel_stale_and_corruption() {
    let root = full_storage();
    let ri = counted(fresh_ri());
    persist(&root, &ri);
    let (probed, probe) = with_probe(&root);
    let counts = CorpusProviderCountsStore::new(Arc::clone(&probed));

    // Migration sentinel: an empty blob is a miss, even with v4 rows still present.
    overwrite_counts_blob(&counts, SPLIT_MODEL, INVALIDATED_COUNTS_SENTINEL.to_vec());
    assert_miss(&probed, &probe, &counts, SPLIT_MODEL);

    // Stale frame: the real frame with the previous format version byte.
    let mut stale = ri.serialize_counts();
    stale[4] = BASIS_FORMAT_VERSION.wrapping_sub(1);
    overwrite_counts_blob(&counts, SPLIT_MODEL, stale);
    assert_miss(&probed, &probe, &counts, SPLIT_MODEL);

    // No counts row under the key, while the term rows survive.
    probed
        .row_store()
        .delete("corpus_provider_counts", &StoragePredicate::IsTrue)
        .expect("drop counts row");
    assert_miss(&probed, &probe, &counts, SPLIT_MODEL);

    // Non-empty and not a frame: corruption propagates, and is not a miss.
    overwrite_counts_blob(&counts, SPLIT_MODEL, b"JUNK-not-a-counts-frame".to_vec());
    probe.refuse_all_reads(true);
    let (outcome, miss) = in_transaction(&probed, |rows| {
        let mut fresh = fresh_ri();
        (
            counts.restore_counts_from(&mut fresh, SPLIT_MODEL, MODEL_VERSION, rows),
            counts.restore_misses_from(
                SPLIT_MODEL,
                MODEL_VERSION,
                &fresh_ri().serialize_counts(),
                rows,
            ),
        )
    });
    probe.refuse_all_reads(false);
    assert!(
        matches!(outcome, Err(CorpusKitError::DecodingFailure(_))),
        "corrupt non-empty blob propagates"
    );
    assert_eq!(miss, Ok(false), "a corrupt blob is not a miss");

    // A malformed counts row reads as no row, as the existing reader does.
    let malformed_row = BTreeMap::from([
        ("model_id".to_string(), text(SPLIT_MODEL)),
        ("model_version".to_string(), text(MODEL_VERSION)),
        ("counts".to_string(), TypedValue::Null),
        ("doc_count".to_string(), int(DOCUMENT_COUNT as i64)),
        ("vocab_size".to_string(), int(0)),
        ("updated_at".to_string(), TypedValue::Timestamp(NOW_MILLIS)),
    ]);
    probe.serve("corpus_provider_counts", vec![StorageRow::new(malformed_row)]);
    let root_rows = probed.row_store();
    let mut fresh = fresh_ri();
    assert_eq!(
        counts.restore_counts_into(&mut fresh, SPLIT_MODEL, MODEL_VERSION),
        Ok(false),
        "a malformed counts row restores nothing"
    );
    assert_eq!(
        counts.restore_misses_from(
            SPLIT_MODEL,
            MODEL_VERSION,
            &fresh_ri().serialize_counts(),
            &root_rows,
        ),
        Ok(true),
        "a malformed counts row is a miss"
    );
    probe.stop_serving();
}
