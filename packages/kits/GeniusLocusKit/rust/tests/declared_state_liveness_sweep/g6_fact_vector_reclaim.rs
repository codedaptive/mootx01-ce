// codechi:test rit
// MARK: - G6: fact vector reclaim after inline write

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use corpus_kit::encoder::{EncoderError, EncoderModelSpec, Pooling as EncoderPooling, SpanEncoder};
use locus_kit::kg_fact::{KGFactExtractionMetadata, KGFactOrigin};
use persistence_kit::{Column, StoragePredicate, TypedValue};

use super::support::{assert_live_set, cluster_a, provisioned, raws, seed, set_drawer_bitmaps, NOW};

/// Test-only span encoder: every span is the same axis-0 vector.
struct StubEncoder {
    spec: EncoderModelSpec,
}

impl StubEncoder {
    fn new() -> Self {
        StubEncoder {
            spec: EncoderModelSpec {
                model_id: "stub-declared-state-fact-encoder".to_string(),
                model_version: "v1".to_string(),
                dim: 4,
                query_prefix: String::new(),
                doc_prefix: String::new(),
                pooling: EncoderPooling::Mean,
                tokenizer_hash: "stub".to_string(),
                window_words: 4,
                overlap_divisor: 2,
                max_spans: 4,
                max_sequence: 256,
            },
        }
    }
}

impl SpanEncoder for StubEncoder {
    fn spec(&self) -> &EncoderModelSpec {
        &self.spec
    }
    fn encode_query(&self, _text: &str) -> Result<Vec<f32>, EncoderError> {
        Ok(vec![1.0, 0.0, 0.0, 0.0])
    }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        Ok(spans.iter().map(|_| vec![1.0, 0.0, 0.0, 0.0]).collect())
    }
}

/// G6: a fact filed inline from a source drawer of raw r keeps its vectors
/// (bit 14 set) iff r is Cluster A. The inline reclaim deletes the vectors and
/// clears bit 14 for every retired raw (the complement of A).
#[test]
// slow: every declared state raw is filed and checked through the public fact-vector path so the observed set can equal Cluster A exactly.
fn g6_inline_fact_vectors_stay_indexed_exactly_for_cluster_a() {
    let (mut coord, handle, storage) = provisioned("g6-reclaim");
    coord.register_span_encoder(&handle, Arc::new(StubEncoder::new()));
    let source = seed(&coord, &handle, &storage, "reclaim source", 0, 0);
    let mut observed = BTreeSet::new();
    for r in raws() {
        set_drawer_bitmaps(&storage, &source, r, 0);
        let fact_id = format!("reclaim-fact-{r}");
        coord
            .add_kg_fact_with_id_origin_and_extraction(
                &handle,
                &fact_id,
                "alpha project",
                "is owned by",
                &format!("beta team {r}"),
                &source,
                &KGFactOrigin::default(),
                &KGFactExtractionMetadata::default(),
                NOW,
            )
            .expect("file fact");
        let estate = coord.estate_for(&handle).expect("estate");
        let fact = estate
            .all_kg_facts_including_retired()
            .expect("kg facts")
            .into_iter()
            .find(|f| f.id == fact_id)
            .expect("filed fact");
        if fact.is_fact_vectors_indexed() {
            observed.insert(r);
        }
    }
    assert_live_set("G6 fact vectors indexed after inline write", &observed, &cluster_a());
}

/// G6 duty twin: every fact starts with bit 14 set. The retired-fact sweep keeps
/// bit 14 and span rows iff the fact's own state raw is Cluster A, clearing both
/// for retired raws, through the public batch entry.
#[test]
// slow: every declared state raw is filed and checked through the public fact-vector path so the observed set can equal Cluster A exactly.
fn g6_duty_fact_vectors_retained_exactly_for_cluster_a() {
    let (mut coord, handle, storage) = provisioned("g6-duty");
    coord.register_span_encoder(&handle, Arc::new(StubEncoder::new()));
    let source = seed(&coord, &handle, &storage, "duty source", 0, 0);
    let mut observed = BTreeSet::new();
    let mut indexed_before = BTreeSet::new();
    let mut indexed_after = BTreeSet::new();
    for r in raws() {
        let fact_id = format!("duty-fact-{r}");
        coord.add_kg_fact_with_id_origin_and_extraction(&handle, &fact_id, "alpha project", "is owned by", "beta team", &source,
            &KGFactOrigin::default(), &KGFactExtractionMetadata::default(), NOW).expect("file fact");
        let store = coord.vector_store_for(&handle).expect("vector store");
        let rows = || store.span_vectors(&[fact_id.as_str()], "stub-declared-state-fact-encoder").expect("span rows").remove(&fact_id).unwrap_or_default();
        assert!(!rows().is_empty(), "raw {r}: control: active source must create fact vectors");
        // The retired-fact sweep reads the fact's own state, so the raw under test
        // goes on the kg_facts row, as the Swift sweep seeds it.
        storage
            .row_store()
            .update(
                "kg_facts",
                BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(r))]),
                &StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text(fact_id.clone())),
            )
            .expect("seed fact state raw");
        let estate = coord.estate_for(&handle).expect("estate");
        let fact = estate
            .all_kg_facts_including_retired()
            .expect("kg facts before duty")
            .into_iter()
            .find(|f| f.id == fact_id)
            .expect("filed fact before duty");
        if fact.is_fact_vectors_indexed() {
            indexed_before.insert(r);
        }
        coord.run_span_encode_batch_with(&handle, Some(&StubEncoder::new()), &store, 64, NOW).expect("duty batch");
        let fact = estate
            .all_kg_facts_including_retired()
            .expect("kg facts after duty")
            .into_iter()
            .find(|f| f.id == fact_id)
            .expect("filed fact after duty");
        if fact.is_fact_vectors_indexed() {
            indexed_after.insert(r);
        }
        if !rows().is_empty() { observed.insert(r); }
    }
    assert_live_set("G6 duty precondition: every fact is filed with bit 14 set", &indexed_before, &raws().collect());
    assert_live_set("G6 duty retained bit 14", &indexed_after, &cluster_a());
    assert_live_set("G6 duty retained fact vectors", &observed, &cluster_a());
}
