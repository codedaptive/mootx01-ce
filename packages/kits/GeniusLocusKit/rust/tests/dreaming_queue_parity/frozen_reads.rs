// codechi:test rit
//! Frozen reads write no traces, create no queue file and enqueue no
//! dreaming work.

use std::sync::Arc;
use std::collections::HashMap;

use crate::attached_corpus::register_attached;
use genius_locus_kit::signal_read::{SignalKind, SignalReadRequest, SignalScope, SignalSelector};
use genius_locus_kit::{SchedulerNoopDispatcher, SerialLaneScheduler};
use genius_locus_kit::recall::RecallShape;
use genius_locus_kit::recall::{GLKRecallMode, GLKRecallRequest, GLKRecallScoring,
    RecallFallbackPolicy,
    RecallOrigin,
};
use locus_kit::filter::Filter;
use persistence_kit::Storage;
use persistence_kit::inmemory::InMemoryStorage;
use synapsekit::VectorStore;

use super::support::{readonly_attached_corpus, recall_all, FrozenEncoder, FrozenFixture, NOW_MS};

#[test]
fn frozen_dreaming_queue_mount_is_transient_for_the_handle() {
    let fx = FrozenFixture::new("frozen-mount");
    let before = fx.snapshot();
    fx.coord.mount_dreaming_queue(&fx.handle);
    fx.coord.mount_dreaming_queue(&fx.handle);
    assert!(fx.coord.dreaming_queue_is_mounted(&fx.handle));
    assert_eq!(fx.coord.dreaming_queue_pending_count(&fx.handle), Some(0));
    fx.assert_unchanged(before);
}

#[test]
fn frozen_container_read_without_provider_answers_no_published_provider() {
    let fx = FrozenFixture::new("frozen-no-provider");
    let before = fx.snapshot();
    let result = fx.coord.query_signal(&fx.handle, SignalReadRequest {
        query: "dreaming test".into(),
        signal: SignalSelector { kind: SignalKind::Centroid, model: "arctic".into(), scope: SignalScope::Estate },
        mode: "only".into(), filter: Filter::All(vec![]), limit: 10, budget: None,
    }, NOW_MS).unwrap();
    assert_eq!(result.read_receipt.availability, "missing");
    assert_eq!(result.read_receipt.reason.as_deref(), Some("no_published_provider"));
    fx.assert_unchanged(before);
}

#[test]
fn frozen_container_read_creates_no_queue_file() {
    let mut fx = FrozenFixture::new("frozen-container");
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    let vectors = Arc::new(VectorStore::open(storage).unwrap());
    fx.coord.register_vector_store(&fx.handle, vectors);
    fx.coord.register_span_encoder(&fx.handle, Arc::new(FrozenEncoder::new()));
    let before = fx.snapshot();
    let result = fx.coord.query_signal(&fx.handle, SignalReadRequest {
        query: "dreaming test".into(),
        signal: SignalSelector { kind: SignalKind::Centroid, model: "arctic".into(), scope: SignalScope::Estate },
        mode: "only".into(), filter: Filter::All(vec![]), limit: 10, budget: None,
    }, NOW_MS).unwrap();
    assert!(result.items.is_empty());
    assert_eq!(result.read_receipt.availability, "missing");
    assert_eq!(result.read_receipt.reason.as_deref(), Some("frozen_checkpoints_unavailable"));
    assert_eq!(result.read_receipt.applied_signal, None);
    assert_eq!(result.read_receipt.resolved_model_id, None);
    fx.assert_unchanged(before);
}

#[test]
fn frozen_external_recall_creates_no_queue_file() {
    let mut fx = FrozenFixture::with_indexed_corpus("frozen-recall");
    let corpus = readonly_attached_corpus(&fx.coord, &fx.handle);
    register_attached(&mut fx.coord, &fx.handle, corpus);
    fx.coord.register_span_encoder(&fx.handle, Arc::new(FrozenEncoder::new()));
    let before = fx.snapshot();
    assert!(before.sidecar.is_some(), "the writable phase must leave a vector sidecar for the frozen read");
    let request = GLKRecallRequest::new(recall_all(), GLKRecallMode::UnionBest, GLKRecallScoring::Rrf,
        50, RecallFallbackPolicy::FailClosed, RecallOrigin::External)
        .with_query_text("dreaming test drawer")
        .with_recall_shape(RecallShape::new(HashMap::new(), None).with_formula("raw"))
        .with_trace_limit(10);
    let result = fx.coord.recall_scored(&fx.handle, request, NOW_MS).unwrap();
    assert!(result.hits.len() >= 2, "shaped recall must return at least two hits");
    assert!(!fx.coord.dreaming_queue_is_mounted(&fx.handle), "frozen recall must not mount dreaming queue");
    fx.assert_unchanged(before);
}

#[test]
fn frozen_signal_scheduler_creates_no_queue_file() {
    let fx = FrozenFixture::new("frozen-scheduler");
    let before = fx.snapshot();
    let lane = SerialLaneScheduler::for_estate(&fx.coord, &fx.handle, SchedulerNoopDispatcher).unwrap();
    assert!(!lane.has_drain_lease(), "frozen scheduler must use a transient lane");
    fx.assert_unchanged(before);
}
