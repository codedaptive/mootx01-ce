//! An estate with no Corpus: the scope comes from the fact path only (the fixture has no tunnel), never the newest rows.

use std::sync::Arc;

use cognition_kit::scoped_recall::{run_scoped_recall, SCOPED_DEFAULT_SCOPE_HITS, SCOPED_DEFAULT_SEED_FACTS};
use genius_locus_kit::coordinator::EstateCoordinator;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use locus_kit::filter::Filter;
use locus_kit::kg_fact::KGFactOrigin;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use synapsekit::VectorStore;

use crate::scoped_frame::frame;

use super::support::{KeywordEncoder, NOW};

/// Twin of Swift `noCorpusScopeComesFromFacts`.
#[test]
fn no_corpus_scope_comes_from_facts() {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn locus_kit::drawer_store::DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let h = coord.open(store, OwnerCredentials::new("owner"), 0, 100).expect("open");
    let vector_storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::InMemory,
    )));
    coord.register_vector_store(&h, Arc::new(VectorStore::open(vector_storage).expect("vector store")));
    coord.register_span_encoder(&h, Arc::new(KeywordEncoder::new()));
    // No corpus is registered: the cue's corpus lanes cannot run.
    // The fact source: [0, 0, 1, 1] normalised, cosine 0.707 with the fact's
    // subject half, so it is also the fact's best memory.
    let source = coord
        .capture(&h, frame("Bruno Petrov said the aunt email address is aunt@example.com"), NOW)
        .expect("capture");
    // The newest drawer: shares the question's words, names no cue word, is
    // no fact's source, has no tunnel. [0, 0, 0, 1], cosine 0 with both
    // fact halves. A locus-lane cue recall would take it first.
    let newest = coord
        .capture(&h, frame("aunt email address kept on the card by the door"), NOW + 2)
        .expect("capture");
    // The seed fact the cue "Bruno Petrov" reaches by fact vector.
    coord
        .add_kg_fact_with_origin(
            &h, "Bruno Petrov", "keeps", "a kayak", &source.id,
            &KGFactOrigin { added_by: "scoped-recall-tests".to_string(), ..KGFactOrigin::default() },
            NOW + 3,
        )
        .expect("fact");
    let mut batches = 0;
    while batches < 8 && coord.run_span_encode_batch(&h, NOW + 4).expect("span batch") > 0 {
        batches += 1;
    }
    assert!(batches < 8, "the span debt drains");

    // fact_matches 1: the fact's one best memory is its source (0.707 over
    // the newest drawer's 0), so the fact match adds nothing new.
    let result = run_scoped_recall(
        &coord, &h, "Bruno Petrov", "aunt email address kept", "", Filter::Unconfirmed, 10,
        SCOPED_DEFAULT_SCOPE_HITS, SCOPED_DEFAULT_SEED_FACTS, 1, NOW + 10,
    );
    let matches = result.expect("a missing Corpus is no cue hits, not an error");
    let route = |id: &str| matches.iter().find(|m| m.id == id).map(|m| m.source.clone());
    assert_eq!(route(&newest.id), None, "the newest drawer no fact reaches never enters the scope");
    assert_eq!(route(&source.id).as_deref(), Some("fact"), "the fact source enters by the fact route");
}
