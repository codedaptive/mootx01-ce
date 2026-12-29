//! The real estate every span-hit test runs on: drawers, lexical corpus, stored span vectors and the span rerank.

use std::sync::atomic::AtomicUsize;
use std::sync::Arc;

use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::span_rerank::SynapseSpanVectorReader;
use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::{CaptureFrame, TunnelCaptureFrame};
use persistence_kit::{inmemory::InMemoryStorage, BackendConfiguration, EstateConfiguration, Storage};
use synapsekit::{SpanVectorInput, VectorStore};

use crate::support::attached_corpus::attached_corpus;

use super::{LexicalProvider, PublishedRows, QueryAxis, MODEL, NOW, OLD};

pub(crate) struct Fixture {
    pub(crate) coord: EstateCoordinator,
    pub(crate) handle: EstateHandle,
    pub(crate) outside: Drawer,
    pub(crate) target: Drawer,
    pub(crate) no_span: Drawer,
    pub(crate) bridge: Drawer,
    pub(crate) walk: Drawer,
    pub(crate) source: Arc<PublishedRows>,
}

fn memory_storage() -> Arc<dyn Storage> {
    Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(), BackendConfiguration::InMemory,
    )))
}

fn capture(coord: &EstateCoordinator, handle: &EstateHandle, text: &str, event: i64) -> Drawer {
    let mut frame = CaptureFrame::new(
        text, CaptureChannel::Typed, "ledger", LatticeAnchor::udc("94"),
        "recipe-span-integration", "fixture-v1",
    );
    frame.wing = Some("ops".into());
    frame.event_time = Some(event);
    coord.capture(handle, frame, NOW).expect("capture real estate drawer")
}

fn span(index: u32, int8: Vec<i8>, start: usize, end: usize) -> SpanVectorInput {
    SpanVectorInput {
        index, int8, scale: 0.0078125, start_word: start, end_word: end,
        content_version: "fixture-content-v1".into(),
    }
}

impl Fixture {
    pub(crate) fn new(defer_target: bool) -> Self {
        let mut coord = EstateCoordinator::new();
        let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("store"));
        let handle = coord.open(store, OwnerCredentials::new("recipe-span-integration"), 0, 100)
            .expect("open real coordinator");
        let outside = capture(&coord, &handle, "reactor reactor reactor reactor reactor schedule", OLD);
        let target = capture(&coord, &handle,
            "reactor schedule alpha beta gamma delta epsilon zeta eta theta", NOW);
        let no_span = capture(&coord, &handle,
            "reactor schedule alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu nu xi", NOW + 1_000);
        let bridge = capture(&coord, &handle, "transit connection through corridor", OLD);
        let walk = capture(&coord, &handle, "silent harbor terminal cobalt", OLD);
        // Positive lexical IDF: the query occurs in three of fifteen records,
        // and different lengths/frequencies give distinct, known BM25 ranks.
        let mut drawers = vec![outside.clone(), target.clone(), no_span.clone(), bridge.clone(), walk.clone()];
        for i in 0..10 {
            drawers.push(capture(&coord, &handle, &format!("invoice archive receipt number {i}"), OLD));
        }
        let corpus = attached_corpus(&coord, &handle, vec![
            EmbeddingModelConfig::Pretrained { provider: Box::new(LexicalProvider) },
        ]);
        for drawer in &drawers {
            corpus.index_content(&drawer.id, NOW).expect("index real drawer text");
        }
        coord.register_corpus(&handle, corpus).expect("register the attached corpus");

        let vectors = Arc::new(VectorStore::open(memory_storage()).expect("real span vector store"));
        vectors.write_span_vectors(&outside.id, MODEL, "1.0.0", &[
            span(1, vec![127, 0, 0, 0], 0, 3),
        ], NOW).expect("outside span");
        // Two candidates, not a canned hit: GLK must choose index 2's cosine
        // 64/128 = 0.5 instead of index 0's 16/128 = 0.125.
        vectors.write_span_vectors(&target.id, MODEL, "1.0.0", &[
            span(0, vec![16, 0, 0, 0], 0, 2),
            span(2, vec![64, 0, 0, 0], 2, 5),
        ], NOW).expect("target spans");
        vectors.write_span_vectors(&walk.id, MODEL, "1.0.0", &[
            span(4, vec![96, 0, 0, 0], 1, 4),
        ], NOW).expect("walk-only drawer really has stored vectors");
        let source = Arc::new(PublishedRows {
            reader: SynapseSpanVectorReader(vectors),
            defer_id: defer_target.then(|| target.id.clone()), reads: AtomicUsize::new(0),
        });
        coord.register_span_rerank(&handle, Arc::new(QueryAxis), source.clone(), 30);
        Self { coord, handle, outside, target, no_span, bridge, walk, source }
    }

    pub(crate) fn connect(&self, from: &Drawer, to: &Drawer) {
        let mut tunnel = TunnelCaptureFrame::new(
            "ops", "ledger", "ops", "ledger", "relates", "recipe-span-integration",
        );
        tunnel.source_drawer_id = Some(from.id.clone());
        tunnel.target_drawer_id = Some(to.id.clone());
        self.coord.capture_tunnel(&self.handle, tunnel, NOW).expect("real graph edge");
    }
}
