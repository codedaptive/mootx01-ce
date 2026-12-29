// caller_read_assertions.rs: the shared assertions that counts reads through caller rows agree with the
// public reads.

use crate::corpus_provider_counts_store::CorpusProviderCountsStore;
use crate::TrainableEmbeddingBasis;
use persistence_kit::Storage;
use std::sync::Arc;
use synapsekit::EmbeddingProvider;
use super::real_provider::{fresh_for, RealProvider};
use super::root_probe::RootProbe;
use super::storage_fixtures::in_transaction;
use super::test_constants::MODEL_VERSION;

/// Restores through the caller's transaction handle with every root read refused, then
/// through the public path with reads allowed. Both must reproduce the trained counts.
pub(super) fn assert_caller_restore_reproduces(
    probed: &Arc<dyn Storage>,
    probe: &RootProbe,
    counts: &CorpusProviderCountsStore,
    trained: &RealProvider,
) {
    let model = trained.model_id();
    probe.refuse_all_reads(true);
    let (outcome, restored) = in_transaction(probed, |rows| {
        let opened_before = probe.transaction_count();
        let mut fresh = fresh_for(model);
        let outcome = counts.restore_counts_from(&mut fresh, model, MODEL_VERSION, rows);
        assert_eq!(
            probe.transaction_count(),
            opened_before,
            "restore opens no transaction of its own"
        );
        (outcome, fresh)
    });
    probe.refuse_all_reads(false);
    assert_eq!(outcome, Ok(true), "caller-row restore of {model}");
    assert_eq!(
        restored.serialize_counts(),
        trained.serialize_counts(),
        "caller-row state of {model}"
    );
    let mut public = fresh_for(model);
    assert_eq!(
        counts.restore_counts_into(&mut public, model, MODEL_VERSION),
        Ok(true)
    );
    assert_eq!(
        public.serialize_counts(),
        trained.serialize_counts(),
        "public state of {model}"
    );
}

/// The term-payload, vocabulary and miss reads through caller rows agree with the public reads.
pub(super) fn assert_caller_reads_agree(
    probed: &Arc<dyn Storage>,
    probe: &RootProbe,
    counts: &CorpusProviderCountsStore,
    trained: &RealProvider,
) {
    let model = trained.model_id();
    let sorted = |mut rows: Vec<(String, Vec<u8>)>| {
        rows.sort();
        rows
    };
    let public_payloads = sorted(counts.load_term_payloads(model).expect("public payloads"));
    let public_vocab = sorted(
        counts
            .load_vocab(model, MODEL_VERSION)
            .expect("public vocabulary"),
    );
    let current_frame = fresh_for(model).serialize_counts();
    probe.refuse_all_reads(true);
    let (payloads, vocab, miss) = in_transaction(probed, |rows| {
        (
            counts.load_term_payloads_from(model, rows),
            counts.load_vocab_from(model, MODEL_VERSION, rows),
            counts.restore_misses_from(model, MODEL_VERSION, &current_frame, rows),
        )
    });
    probe.refuse_all_reads(false);
    assert_eq!(payloads.map(sorted), Ok(public_payloads), "payloads of {model}");
    assert_eq!(vocab.map(sorted), Ok(public_vocab), "vocabulary of {model}");
    assert_eq!(miss, Ok(false), "a valid counts row is not a miss");
}

/// A miss: the restore answers Ok(false), leaves a fresh provider untouched, and the miss
/// predicate agrees. All of it runs through caller rows with root reads refused.
pub(super) fn assert_miss(
    probed: &Arc<dyn Storage>,
    probe: &RootProbe,
    counts: &CorpusProviderCountsStore,
    model: &str,
) {
    let untouched = fresh_for(model).serialize_counts();
    probe.refuse_all_reads(true);
    let (outcome, miss, state) = in_transaction(probed, |rows| {
        let mut fresh = fresh_for(model);
        let outcome = counts.restore_counts_from(&mut fresh, model, MODEL_VERSION, rows);
        let miss = counts.restore_misses_from(model, MODEL_VERSION, &untouched, rows);
        (outcome, miss, fresh.serialize_counts())
    });
    probe.refuse_all_reads(false);
    assert_eq!(outcome, Ok(false), "miss restores nothing");
    assert_eq!(miss, Ok(true), "miss predicate agrees");
    assert_eq!(state, untouched, "fresh provider untouched");
}
