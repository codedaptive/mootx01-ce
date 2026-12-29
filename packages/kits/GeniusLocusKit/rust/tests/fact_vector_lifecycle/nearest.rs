// codechi:test zit
// The lexical read's whole-fact fallback, and the two edges of
// `facts_nearest` that need an encoder: a `Text` probe is encoded with
// `encode_query`, and without an encoder a `Text` probe reads nothing.

use std::sync::Arc;

use genius_locus_kit::fact_vectors::{FactHalf, FactProbe};
use genius_locus_kit::span_rerank::dot_query;

use super::support::{file, provision, StubEncoder, NOW};

#[test]
fn lexical_fallback_is_the_whole_fact() {
    let (coord, h, _, _) = provision();
    // Filed by hand: no extraction metadata, so the search projection is
    // empty and the read indexes the whole fact in its place.
    file(&coord, &h, "fact-subject", "alpha project", "the beta team");
    file(&coord, &h, "fact-other", "gamma", "delta");
    let hits = coord.facts_matching_text(&h, "alpha project", 5).expect("facts_matching_text");
    assert_eq!(
        hits.iter().map(|m| m.fact_id.as_str()).collect::<Vec<_>>(),
        vec!["fact-subject"],
        "a query naming only the subject reaches the fact without an encoder"
    );
}

#[test]
fn nearest_text_probe() {
    let (mut coord, h, store, _) = provision();
    file(&coord, &h, "fact-alpha", "alpha project", "the beta team");
    file(&coord, &h, "fact-gamma", "gamma", "delta");
    assert!(coord.facts_nearest(&h, &FactProbe::Text("alpha".to_string()), 5).unwrap().is_empty());

    coord.register_span_encoder(&h, Arc::new(StubEncoder::new()));
    let encoder = StubEncoder::new();
    coord.run_span_encode_batch_with(&h, Some(&encoder), &store, 64, NOW).expect("duty batch");
    let hits = coord.facts_nearest(&h, &FactProbe::Text("alpha".to_string()), 5).unwrap();
    // Probe [1,0,0,0]. fact-alpha's subject half is quantised [127,0,0,0] at
    // scale 1/127; fact-gamma's halves both point along axis 1.
    assert_eq!(hits.iter().map(|m| m.fact_id.as_str()).collect::<Vec<_>>(), vec!["fact-alpha", "fact-gamma"]);
    assert_eq!(hits.iter().map(|m| m.half).collect::<Vec<_>>(), vec![FactHalf::Subject, FactHalf::Subject]);
    assert_eq!(hits[0].score, dot_query(&[1.0, 0.0, 0.0, 0.0], &[127, 0, 0, 0], 1.0f32 / 127.0));
    assert_eq!(hits[1].score, 0.0);
    assert!(coord.facts_nearest(&h, &FactProbe::Text("alpha".to_string()), 0).unwrap().is_empty());
}
