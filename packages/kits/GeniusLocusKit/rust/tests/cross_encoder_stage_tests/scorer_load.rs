// codechi:test rit
// The scorer factory seam: one load on the first rerank, and a failed load
// that waits for its retry time. The root declares this module only with the
// `test-seams` and `cross-encoder` features, the tests' own gate.

use std::sync::Mutex;

use corpus_kit::encoder::RerankDirective;
use genius_locus_kit::cross_encoder_stage::{reason, CrossEncoderStatus};

use super::open_estate;
use super::support::{request, FakePairScorer, NOW, QUERY};
#[cfg(all(feature = "test-seams", feature = "cross-encoder"))]
use crate::fixed_directory_resolver::FixedDirectoryResolver;

#[cfg(all(feature = "test-seams", feature = "cross-encoder"))]
#[test]
fn counting_factory_loads_once_on_first_rerank() {
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::Arc;
    let (mut coord, h) = open_estate();
    coord.set_model_directory_resolver(Box::new(FixedDirectoryResolver(std::env::temp_dir())));
    let call_count = Arc::new(AtomicU32::new(0));
    let call_count2 = Arc::clone(&call_count);
    let (factory_scorer, _) = FakePairScorer::new("none", false);
    // Wrap in Option so the closure can take ownership on first call.
    let scorer_cell = Arc::new(Mutex::new(Some(factory_scorer)));
    coord.install_pair_scorer_maker(Some(Box::new(move |_, _, _| {
        call_count2.fetch_add(1, Ordering::SeqCst);
        let scorer = scorer_cell.lock().unwrap().take()
            .expect("factory called more than once");
        Ok(scorer)
    })));

    let r1 = coord
        .recall_scored(&h, request(20, Some(QUERY), None, Some(RerankDirective::apply(None))), NOW + 1000)
        .unwrap();
    let rep1 = r1.cross_encoder.as_ref().unwrap();
    assert_eq!(rep1.status, CrossEncoderStatus::Applied, "first apply must succeed");
    assert!(rep1.cold_load, "the first rerank loads the model");

    let r2 = coord
        .recall_scored(&h, request(20, Some(QUERY), None, Some(RerankDirective::apply(None))), NOW + 1000)
        .unwrap();
    let rep2 = r2.cross_encoder.as_ref().unwrap();
    assert_eq!(rep2.status, CrossEncoderStatus::Applied, "second apply must succeed");
    assert!(!rep2.cold_load, "the second rerank finds the scorer resident");
    assert_eq!(call_count.load(Ordering::SeqCst), 1, "factory must be called exactly once");
}

/// A present model whose load fails skips that rerank (the incoming order
/// stands) with `temporarily_unavailable`, and the next rerank before the
/// retry time does not even try to load.
#[cfg(all(feature = "test-seams", feature = "cross-encoder"))]
#[test]
fn failed_load_degrades_temporarily_and_skips_until_the_retry_time() {
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::Arc;
    let (mut coord, h) = open_estate();
    coord.set_model_directory_resolver(Box::new(FixedDirectoryResolver(std::env::temp_dir())));
    let call_count = Arc::new(AtomicU32::new(0));
    let call_count2 = Arc::clone(&call_count);
    coord.install_pair_scorer_maker(Some(Box::new(move |_, _, _| {
        call_count2.fetch_add(1, Ordering::SeqCst);
        Err(corpus_kit::encoder::EncoderError::LoadFailed("out of memory".into()))
    })));
    for _ in 0..2 {
        let r = coord
            .recall_scored(&h, request(20, Some(QUERY), None, Some(RerankDirective::apply(None))), NOW + 1000)
            .unwrap();
        let rep = r.cross_encoder.as_ref().unwrap();
        assert_eq!(rep.status, CrossEncoderStatus::Degraded);
        assert_eq!(rep.reason.as_deref(), Some(reason::TEMPORARILY_UNAVAILABLE));
    }
    assert_eq!(call_count.load(Ordering::SeqCst), 1, "the second rerank is inside the retry wait: no load attempt");
}
