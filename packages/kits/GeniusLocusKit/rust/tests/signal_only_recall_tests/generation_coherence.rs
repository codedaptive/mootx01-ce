// codechi:test rit
use std::collections::HashMap;
use std::sync::Arc;
use crate::attached_corpus::{attached_corpus, register_attached};
use corpus_kit::EmbeddingModelConfig;
use corpus_kit::provider_coverage_store::CorpusProviderCoverageStore;
use corpus_kit_providers::RandomIndexingProvider;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::signal_read::{SignalKind, SignalReadRequest, SignalScope, SignalSelector};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::Filter;
use locus_kit::frames::CaptureFrame;
use super::support::{fixture, NOW};

#[test]
fn generation_coherence_during_backfill() {
    let f = fixture();
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord.open(store, OwnerCredentials::new("p01-generation-owner"), 0, 100).unwrap();
    let storage = coord.inventory_snapshot_storage(&handle).unwrap();
    let corpus = attached_corpus(&coord, &handle, vec![
        EmbeddingModelConfig::RandomIndexing { provider: Box::new(RandomIndexingProvider::new()) },
    ]);
    let mut bodies = HashMap::new();
    for source in &f.sources {
        let mut frame = CaptureFrame::new(&source.text, CaptureChannel::Typed, "p01-generation",
            LatticeAnchor::udc("000"), "p01-tests", &f.model);
        frame.wing = Some(source.wing.clone());
        let drawer = coord.capture(&handle, frame, NOW).unwrap();
        assert!(corpus.index_content(&drawer.id, NOW).unwrap(), "captured source {} must index", source.key);
        bodies.insert(drawer.id, source.text.clone());
    }
    corpus.reindex(NOW).unwrap();
    register_attached(&mut coord, &handle, corpus.clone());
    let coverage = CorpusProviderCoverageStore::new(storage.clone());
    let old_generation = corpus.provider_generations().into_iter()
        .find(|(model, _)| model == &f.model).unwrap().1;
    assert_eq!(coverage.covered_content_ids(&f.model, &old_generation).unwrap(),
        bodies.keys().cloned().collect());
    let selected = |query: &str| SignalReadRequest {
        query: query.to_string(),
        signal: SignalSelector { kind: SignalKind::Dense, model: f.model_alias.clone(), scope: SignalScope::Estate },
        mode: "only".into(), filter: Filter::Unconfirmed, limit: 50, budget: Some(50),
    };
    let baseline = coord.query_signal(&handle, selected(&f.query), NOW).unwrap();
    assert!(!baseline.items.is_empty());
    assert_eq!(baseline.read_receipt.generation.as_deref(), Some(old_generation.as_str()));

    // The population changes without rewriting any existing vector or coverage.
    // Force native training through the corpus path to publish a different
    // basis. The new drawer is filed through the estate alone, so no corpus
    // index or queue sees it: only the training population changes.
    let mut change = CaptureFrame::new(
        "Retry jobs enter a new maritime logistics context with harbors cargo vessels and tides.",
        CaptureChannel::Typed, "p01-generation", LatticeAnchor::udc("000"), "p01-tests", &f.model);
    change.wing = f.sources.first().map(|source| source.wing.clone());
    coord.estate_for(&handle).unwrap().capture(change, NOW + 1).unwrap();
    let generations = corpus.train_trainable_slots(NOW + 1, true).unwrap();
    let new_generation = &generations[&f.model];
    assert_ne!(new_generation, &old_generation, "the native basis must genuinely change");
    assert!(coverage.covered_content_ids(&f.model, new_generation).unwrap().is_empty());
    let before_backfill = coord.query_signal(&handle, selected(&f.query), NOW + 1).unwrap();
    assert!(before_backfill.items.is_empty(), "old vectors cannot be attributed to the new basis");
    assert_ne!(before_backfill.read_receipt.availability, "available");

    // batch_size is a chunk size, not a total budget. Stop after the first
    // committed chunk using the product's existing crash-boundary seam.
    corpus.arm_backfill_fault_hook(Some(Box::new(|phase, index| {
        if phase == "afterCoverage" && index == 0 {
            Err("p01 planned stop after first coverage".into())
        } else { Ok(()) }
    })));
    let interruption = corpus.backfill_provider_coverage(NOW + 2, 1).unwrap_err();
    assert!(format!("{interruption:?}").contains("p01 planned stop after first coverage"));
    corpus.arm_backfill_fault_hook(None);
    let current_ids = coverage.covered_content_ids(&f.model, new_generation).unwrap();
    assert_eq!(current_ids.len(), 1);
    let current_id = current_ids.iter().next().unwrap();
    let partial = coord.query_signal(&handle, selected(&bodies[current_id]), NOW + 2).unwrap();
    assert_eq!(partial.items.iter().map(|row| row.id.clone()).collect::<std::collections::HashSet<_>>(), current_ids,
        "partial availability must include current-basis evidence and exclude every stale-basis source");
    assert_eq!(partial.read_receipt.generation.as_deref(), Some(new_generation.as_str()));
    assert_eq!(partial.read_receipt.availability, "available");
    assert_eq!(partial.read_receipt.coverage.complete, Some(false));
}
