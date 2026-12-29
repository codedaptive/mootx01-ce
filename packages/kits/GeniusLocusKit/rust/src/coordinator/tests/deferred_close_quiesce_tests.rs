use super::*;
use super::support::{open_one_with_vectors, NOW};
use crate::brain::span_encode_duty::{SpanEncodeContext, SpanVectorWriter};

#[path = "../../brain/span_encode_duty/span_encode_test_support.rs"]
mod span_encode_test_support;

#[test]
fn deferred_close_leaves_facts_owed_when_unavailable() {
    for state in ["quiesced", "draining"] {
        let (mut coord, h, _store) = open_one_with_vectors();
        let encoder = Arc::new(span_encode_test_support::CountingEncoder::new());
        coord.register_span_encoder(&h, encoder.clone());
        let control = coord.add_kg_fact(&h, "control", "owns", "object", "", NOW).unwrap();
        let stored = coord.estate_for(&h).unwrap().all_kg_facts_including_retired().unwrap()
            .into_iter().find(|row| row.id == control.id).unwrap();
        assert!(stored.is_fact_vectors_indexed(), "{state}");
        let prior_calls = encoder.calls();
        coord.begin_deferred_fact_vectors(&h).unwrap();
        let fact = coord.add_kg_fact(&h, "alpha subject", "owns", "beta object", "", NOW).unwrap();
        match state {
            "quiesced" => coord.quiesce(&h).unwrap(),
            "draining" => { coord.mount_states.insert(h, EstateMountState::Draining); }
            _ => unreachable!(),
        }
        assert_eq!(coord.end_deferred_fact_vectors(&h, NOW), Ok(0), "{state}");
        assert!(coord.deferred_fact_vectors.borrow().get(&h).is_none(), "{state}");
        assert_eq!(encoder.calls(), prior_calls, "{state}");
        let stored = coord.estate_for(&h).unwrap().all_kg_facts_including_retired().unwrap()
            .into_iter().find(|row| row.id == fact.id).unwrap();
        assert!(!stored.is_fact_vectors_indexed(), "{state}");
    }
}
