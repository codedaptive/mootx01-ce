// codechi:test rit
use super::{support::open_one, *};
use corpus_kit::encoder::EncoderModelSpec;
use crate::brain::duty_queue::DutyKind;
use crate::dead_span_encoder_lane::DeadSpanEncoderLane;
use crate::span_rerank::{SpanEncoderQuerySeam, SynapseSpanVectorReader};
use persistence_kit::inmemory::InMemoryStorage;

#[test]
fn span_encoder_registration_marks_span_encode() {
    let (mut coord, handle) = open_one();
    assert!(coord.duty_census(&handle).is_none());
    let encoder = DeadSpanEncoderLane { spec: EncoderModelSpec::floor(), cause: "test".into() };

    coord.register_span_encoder(&handle, Arc::new(encoder));

    assert!(coord.duty_census(&handle).unwrap().dirty.contains(&DutyKind::SpanEncode));
}

#[test]
fn span_rerank_registration_does_not_mark_span_encode() {
    let (mut coord, handle) = open_one();
    let encoder = DeadSpanEncoderLane { spec: EncoderModelSpec::floor(), cause: "test".into() };
    let storage = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::nil()));
    let vectors = Arc::new(VectorStore::new(storage, None));
    assert!(coord.duty_census(&handle).is_none());

    coord.register_span_rerank(&handle, Arc::new(SpanEncoderQuerySeam(Arc::new(encoder))),
                               Arc::new(SynapseSpanVectorReader(vectors)), 1);

    assert!(!coord.duty_census(&handle).is_some_and(|c| c.dirty.contains(&DutyKind::SpanEncode)));
}

#[test]
fn dead_lane_encoder_registration_does_not_mark_span_encode() {
    let (mut coord, handle) = open_one();
    coord.turn_span_encoder_lane_off(&handle, &EncoderModelSpec::floor(), "dead".into());
    assert!(coord.duty_census(&handle).is_none());
    let encoder = DeadSpanEncoderLane { spec: EncoderModelSpec::floor(), cause: "test".into() };

    coord.register_span_encoder(&handle, Arc::new(encoder));

    assert!(!coord.duty_census(&handle).is_some_and(|c| c.dirty.contains(&DutyKind::SpanEncode)));
}
