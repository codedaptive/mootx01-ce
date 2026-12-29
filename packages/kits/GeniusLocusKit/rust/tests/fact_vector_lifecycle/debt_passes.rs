// codechi:test rit
// Paying the debt: the duty's fact batch moves past a fact that keeps
// failing, the paged and whole reindex fact passes pay every owed fact, and
// an encoder activation puts facts back in debt.

use std::sync::Arc;

use corpus_kit::encoder::{EncoderError, EncoderModelSpec, SpanEncoder};
use locus_kit::encoder_model_store::{EncoderModelRow, EncoderModelStore, Pooling};

use super::support::{fact_lane, file, provision, rows, stored_fact, StubEncoder, MODEL_ID, NOW};

/// The stub encoder, except that any batch holding a span that mentions
/// "poison" fails: the batch call fails, and on the per-fact retry only the
/// poisoned fact fails. Twin of the Swift `PoisonEncoder`.
struct PoisonEncoder(StubEncoder);

impl SpanEncoder for PoisonEncoder {
    fn spec(&self) -> &EncoderModelSpec {
        self.0.spec()
    }
    fn encode_query(&self, text: &str) -> Result<Vec<f32>, EncoderError> {
        self.0.encode_query(text)
    }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        if spans.iter().any(|s| s.contains("poison")) {
            return Err(EncoderError::InferenceFailed("poisoned span".to_string()));
        }
        self.0.encode_spans(spans)
    }
}

/// The duty's fact batch reads after a per-estate cursor, so a fact that
/// always fails at the lowest id does not stop the next fact being paid, and
/// the cursor wraps back to it.
#[test]
fn a_failing_fact_does_not_stop_the_next_one() {
    let (coord, h, store, _) = provision();
    file(&coord, &h, "fact-a-poison", "poison", "the beta team");
    file(&coord, &h, "fact-b-good", "alpha project", "the beta team");
    let encoder = PoisonEncoder(StubEncoder::new());

    let first = coord.run_fact_vector_batch(&h, Some(&encoder), &store, 1, NOW).expect("batch 1");
    assert_eq!((first.encoded, first.failed), (0, 1), "the lowest id fails");
    let second = coord.run_fact_vector_batch(&h, Some(&encoder), &store, 1, NOW).expect("batch 2");
    assert_eq!((second.encoded, second.failed), (1, 0), "the next fact is paid");
    assert_eq!(rows(&store, "fact-b-good", MODEL_ID).len(), 2);

    let third = coord.run_fact_vector_batch(&h, Some(&encoder), &store, 1, NOW).expect("batch 3");
    assert_eq!((third.encoded, third.failed), (0, 1), "the cursor wrapped to the failing fact");
    assert!(!stored_fact(&coord, &h, "fact-a-poison").is_fact_vectors_indexed(), "it stays owed");
}

/// The paged fact pass (the steps AriaMcpKit `run_reindex_responsive` runs
/// with the lock released between pages) reads every owed fact once: a
/// failing fact mid-debt is passed over and the facts behind it are paid.
#[test]
fn the_paged_fact_pass_reads_every_owed_fact() {
    let (mut coord, h, store, _) = provision();
    file(&coord, &h, "fact-1", "alpha project", "the beta team");
    file(&coord, &h, "fact-2-poison", "poison", "the beta team");
    file(&coord, &h, "fact-3", "gamma", "delta");
    coord.register_span_encoder(&h, Arc::new(PoisonEncoder(StubEncoder::new())));
    // One fact per page, so the walk crosses the failing fact on a page of
    // its own and must move past it.
    coord.provision_encoder_batch(&h, 1).expect("encoder_batch");

    coord.prepare_fact_vector_pass(&h).expect("prepare");
    let mut sweep_cursor: Option<String> = None;
    while let Some(next) = coord.sweep_retired_fact_vector_page(&h, sweep_cursor.as_deref()).expect("sweep").next_cursor {
        sweep_cursor = Some(next);
    }
    let (mut encoded, mut pages, mut cursor) = (0usize, 0usize, None::<String>);
    loop {
        let page = coord.encode_owed_fact_vector_page(&h, cursor.as_deref(), NOW).expect("page");
        encoded += page.encoded;
        match page.next_cursor {
            Some(next) => {
                pages += 1;
                cursor = Some(next);
            }
            None => break,
        }
    }

    assert_eq!(encoded, 2);
    assert_eq!(pages, 3, "one page per owed fact");
    assert_eq!(rows(&store, "fact-1", MODEL_ID).len(), 2);
    assert_eq!(rows(&store, "fact-3", MODEL_ID).len(), 2);
    assert_eq!(coord.estate_for(&h).unwrap().count_fact_vector_debt().unwrap(), 1, "only the failing fact stays owed");
}

#[test]
fn activation_puts_facts_back_in_debt() {
    let (mut coord, h, _, storage) = provision();
    coord.register_span_encoder(&h, Arc::new(StubEncoder::new()));
    file(&coord, &h, "fact-1", "alpha project", "the beta team");
    file(&coord, &h, "fact-2", "gamma", "delta");
    assert_eq!(coord.estate_for(&h).unwrap().count_fact_vector_debt().unwrap(), 0);

    let registry = EncoderModelStore::new(storage);
    registry
        .upsert(&EncoderModelRow::new(
            "next-model-w4".to_string(),
            "v2".to_string(),
            4,
            String::new(),
            String::new(),
            Pooling::Mean,
            "next".to_string(),
            4,
            2,
            4,
            256,
            false,
        ))
        .unwrap();
    registry.activate("next-model-w4").unwrap();

    assert_eq!(coord.estate_for(&h).unwrap().count_fact_vector_debt().unwrap(), 2);
    assert_eq!(fact_lane(&coord, &h).pending, 2);
}

/// The reindex pass (AriaMcpKit `run_reindex_responsive`) pays owed facts
/// through `encode_owed_fact_vectors`; this pins that pass.
#[test]
fn reindex_pays_owed_facts() {
    let (mut coord, h, store, _) = provision();
    file(&coord, &h, "fact-r1", "alpha project", "the beta team");
    file(&coord, &h, "fact-r2", "gamma", "delta");
    coord.register_span_encoder(&h, Arc::new(StubEncoder::new()));

    let paid = coord.encode_owed_fact_vectors(&h, NOW).expect("fact pass");

    assert_eq!(paid, 2);
    assert_eq!(rows(&store, "fact-r1", MODEL_ID).len(), 2);
    assert_eq!(rows(&store, "fact-r2", MODEL_ID).len(), 2);
    assert_eq!(fact_lane(&coord, &h).pending, 0);
}
