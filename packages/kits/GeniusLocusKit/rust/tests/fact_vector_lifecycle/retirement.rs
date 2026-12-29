// codechi:test rit
// Retiring a fact deletes its rows: through the verb, through the duty's
// sweep (including after an encoder switch), and when the retire lands
// between the debt read and the write.
// Past 150 lines: its four tests share the `RetiringEncoder` fake, which no other piece uses.

use std::sync::Arc;

use corpus_kit::encoder::{EncoderError, EncoderModelSpec, SpanEncoder};
use genius_locus_kit::brain::duty_queue::DutyKind;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::encoder_model_store::{EncoderModelRow, EncoderModelStore, Pooling};

use super::support::{file, provision, provision_with_store, rows, stored_fact, StubEncoder, MODEL_ID, NOW};

/// The stub encoder, except that the call encoding `subject` (the fact's
/// subject half) first retires `fact_id` through the LocusKit store, as a
/// caller on another thread holding the estate's drawer store can: a retire
/// that lands between the debt read and the write. Drawer spans never carry
/// the subject, so the duty's drawer batch passes through untouched. Twin of
/// the Swift `RetiringEncoder`.
struct RetiringEncoder {
    inner: StubEncoder,
    store: Arc<dyn DrawerStore>,
    fact_id: &'static str,
    subject: &'static str,
    retired: std::sync::atomic::AtomicBool,
}

impl SpanEncoder for RetiringEncoder {
    fn spec(&self) -> &EncoderModelSpec {
        self.inner.spec()
    }
    fn encode_query(&self, text: &str) -> Result<Vec<f32>, EncoderError> {
        self.inner.encode_query(text)
    }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        if spans.contains(&self.subject) && !self.retired.swap(true, std::sync::atomic::Ordering::SeqCst) {
            self.store.withdraw_kg_fact(self.fact_id, "test", None, NOW).expect("withdraw");
        }
        self.inner.encode_spans(spans)
    }
}

fn encoder_row(model_id: &str, version: &str) -> EncoderModelRow {
    EncoderModelRow::new(
        model_id.to_string(),
        version.to_string(),
        4,
        String::new(),
        String::new(),
        Pooling::Mean,
        model_id.to_string(),
        4,
        2,
        4,
        256,
        false,
    )
}

#[test]
fn retire_removes_rows() {
    let (mut coord, h, store, _) = provision();
    coord.register_span_encoder(&h, Arc::new(StubEncoder::new()));
    file(&coord, &h, "fact-retire", "alpha project", "the beta team");
    file(&coord, &h, "fact-keep", "alpha project", "the beta team");
    assert_eq!(rows(&store, "fact-retire", MODEL_ID).len(), 2);

    coord.withdraw_kg_fact(&h, "fact-retire", "test", None, NOW).expect("retire");

    assert!(rows(&store, "fact-retire", MODEL_ID).is_empty());
    assert_eq!(rows(&store, "fact-keep", MODEL_ID).len(), 2, "another fact's rows survive");
    assert!(!stored_fact(&coord, &h, "fact-retire").is_fact_vectors_indexed());
    assert_eq!(coord.estate_for(&h).unwrap().count_retired_fact_vector_holders().unwrap(), 0);
}

#[test]
fn retirement_outside_the_verb_is_swept_by_the_duty() {
    let (mut coord, h, store, _) = provision();
    coord.register_span_encoder(&h, Arc::new(StubEncoder::new()));
    file(&coord, &h, "fact-swept", "alpha project", "the beta team");
    // The extraction publication retires through the store directly, which
    // cannot reach the vector store; this is that path.
    coord.estate_for(&h).unwrap().withdraw_kg_fact("fact-swept", "test", None, NOW).expect("withdraw");
    assert_eq!(rows(&store, "fact-swept", MODEL_ID).len(), 2);
    assert_eq!(coord.estate_for(&h).unwrap().count_retired_fact_vector_holders().unwrap(), 1);
    coord.duty_batch_ran(&h, DutyKind::SpanEncode);
    assert!(
        coord.duty_debt_at(&h, DutyKind::SpanEncode, NOW).expect("duty debt") >= 1,
        "a retired holder is span-encode duty debt, so the duty is queued to sweep it"
    );

    coord.run_span_encode_batch_with(&h, Some(&StubEncoder::new()), &store, 64, NOW).expect("duty batch");

    assert!(rows(&store, "fact-swept", MODEL_ID).is_empty(), "the duty batch sweeps the retired holder");
    assert_eq!(coord.estate_for(&h).unwrap().count_retired_fact_vector_holders().unwrap(), 0);
}

/// An encoder activation clears bit 14 on an active fact and leaves its rows
/// under the replaced model in place; a retire through the store that
/// cannot reach the vector store (the extraction publication's path) then
/// retires the fact. The retire sets the bit, so the duty's sweep deletes the
/// replaced model's rows: no retired fact keeps rows.
#[test]
fn encoder_switch_then_store_retire_leaves_no_rows() {
    let (mut coord, h, store, storage) = provision();
    let registry = EncoderModelStore::new(storage);
    registry.upsert(&encoder_row(MODEL_ID, "v1")).unwrap();
    registry.upsert(&encoder_row("next-model-w4", "v2")).unwrap();
    coord.register_span_encoder(&h, Arc::new(StubEncoder::new()));
    file(&coord, &h, "fact-switched", "alpha project", "the beta team");
    assert_eq!(rows(&store, "fact-switched", MODEL_ID).len(), 2);

    registry.activate("next-model-w4").unwrap();
    assert!(!stored_fact(&coord, &h, "fact-switched").is_fact_vectors_indexed(), "activation put the fact back in debt");
    assert_eq!(rows(&store, "fact-switched", MODEL_ID).len(), 2, "the replaced model's rows are still there");

    coord.estate_for(&h).unwrap().withdraw_kg_fact("fact-switched", "test", None, NOW).expect("withdraw");
    assert!(stored_fact(&coord, &h, "fact-switched").is_fact_vectors_indexed(), "the retire hands the fact to the sweep");
    assert_eq!(coord.estate_for(&h).unwrap().count_retired_fact_vector_holders().unwrap(), 1);

    coord.run_span_encode_batch_with(&h, Some(&StubEncoder::new()), &store, 64, NOW).expect("duty batch");

    assert!(rows(&store, "fact-switched", MODEL_ID).is_empty(), "the replaced model's rows are deleted");
    assert!(rows(&store, "fact-switched", "next-model-w4").is_empty());
    assert!(!stored_fact(&coord, &h, "fact-switched").is_fact_vectors_indexed());
    assert_eq!(coord.estate_for(&h).unwrap().count_retired_fact_vector_holders().unwrap(), 0);
}

/// A fact retired between the debt read and the write leaves no rows: the
/// writer re-reads the fact after its write and deletes the rows of a fact
/// that retired meanwhile. Twin of the Swift
/// `retireBetweenDebtReadAndWriteLeavesNoRows`.
#[test]
fn retire_between_debt_read_and_write_leaves_no_rows() {
    let (mut coord, h, store, _, drawer_store) = provision_with_store();
    file(&coord, &h, "fact-raced", "raced subject", "the beta team");
    assert_eq!(coord.estate_for(&h).unwrap().count_fact_vector_debt().unwrap(), 1);
    // Registered after filing (so filing leaves the fact owed): the
    // registered encoder's model is one of the lanes every delete walks. The
    // batch below runs the retiring encoder, which writes under the same model.
    coord.register_span_encoder(&h, Arc::new(StubEncoder::new()));
    let encoder = RetiringEncoder {
        inner: StubEncoder::new(),
        store: drawer_store,
        fact_id: "fact-raced",
        subject: "raced subject",
        retired: std::sync::atomic::AtomicBool::new(false),
    };

    coord.run_span_encode_batch_with(&h, Some(&encoder), &store, 64, NOW).expect("duty batch");

    assert!(
        encoder.retired.load(std::sync::atomic::Ordering::SeqCst),
        "precondition: the fact was read as owed and retired during its encode"
    );
    // The guard: without the writer's re-read the rows written after the
    // retire would still be here (the fact a holder with bit 14 set).
    assert!(rows(&store, "fact-raced", MODEL_ID).is_empty(), "the writer deletes the rows it wrote");

    coord.run_span_encode_batch_with(&h, Some(&StubEncoder::new()), &store, 64, NOW).expect("sweep");
    assert!(rows(&store, "fact-raced", MODEL_ID).is_empty());
    assert_eq!(coord.estate_for(&h).unwrap().count_retired_fact_vector_holders().unwrap(), 0);
}
