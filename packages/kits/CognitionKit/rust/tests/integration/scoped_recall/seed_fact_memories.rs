//! A memory stating a seed fact enters the scope only through `memories_for_facts_at`.

use std::sync::Arc;

use cognition_kit::scoped_recall::{run_scoped_recall, SCOPED_DEFAULT_SCOPE_HITS, SCOPED_DEFAULT_SEED_FACTS};
use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::fact_vectors::FactProbe;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin,
};
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};
use locus_kit::kg_fact::KGFactOrigin;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use synapsekit::VectorStore;

use crate::support::attached_corpus::attached_corpus;
use crate::support::flat_provider::FlatProvider;
use crate::scoped_frame::frame;

use super::support::{KeywordEncoder, NOW};

/// Twin of Swift `factMatchIsItsOwnRoute`.
#[test]
fn a_memory_stating_a_seed_fact_enters_only_through_memories_for_facts() {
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
    let corpus = attached_corpus(&coord, &h, vec![EmbeddingModelConfig::Pretrained { provider: Box::new(FlatProvider) }]);
    let capture = |content: &str, at: i64| {
        let d = coord.capture(&h, frame(content), at).expect("capture");
        corpus.index_content(&d.id, NOW).expect("index");
        d
    };
    // The cue hit, and the source of the seed fact: [0, 0, 1, 1]
    // normalised, cosine 0.707 with the fact's subject half.
    let hit = capture("Bruno Petrov said the aunt email address is aunt@example.com", NOW);
    // The target: no cue word, no tunnel, no fact names it as source. It
    // says what the fact's body says: [1, 0, 0, 0], cosine 1 with the body
    // half, so it is the fact's best memory.
    let target = capture("the red paddle kayak rests in the boathouse by the lake", NOW + 1);
    // An outsider: [0, 1, 0, 0], cosine 0 with both halves.
    let outsider = capture("grocery list with milk bread and eggs for saturday", NOW + 2);
    // The seed fact: subject half "Bruno Petrov" [0, 0, 1, 0], body half
    // "keeps a kayak" [1, 0, 0, 0]. Filed with the encoder registered, so
    // its two rows are written inline.
    let fact = coord
        .add_kg_fact_with_origin(
            &h, "Bruno Petrov", "keeps", "a kayak", &hit.id,
            &KGFactOrigin { added_by: "scoped-recall-tests".to_string(), ..KGFactOrigin::default() },
            NOW + 3,
        )
        .expect("fact");
    // Pay the drawers' span debt so memories_for_fact_at can read them.
    let mut batches = 0;
    while batches < 8 && coord.run_span_encode_batch(&h, NOW + 4).expect("span batch") > 0 {
        batches += 1;
    }
    assert!(batches < 8, "the span debt drains");
    coord.register_corpus(&h, corpus).expect("register the attached corpus");

    // The only route is the fact match. The target is not a cue hit ...
    let mut cue_frame = RecallFrame::new(vec![Filter::Unconfirmed]);
    cue_frame.hydration_level = HydrationLevel::BitmapOnly;
    cue_frame.limit = Some(SCOPED_DEFAULT_SCOPE_HITS);
    cue_frame.ordering = Ordering::ByEventTimeDesc;
    let cue_hits = coord
        .recall_scored(
            &h,
            GLKRecallRequest::new(
                cue_frame,
                GLKRecallMode::CorpusOnly,
                GLKRecallScoring::Raw,
                SCOPED_DEFAULT_SCOPE_HITS,
                RecallFallbackPolicy::AllowDegraded,
                RecallOrigin::Internal,
            )
            .with_query_text("Bruno Petrov"),
            NOW + 5,
        )
        .expect("cue recall");
    let cue_hit_ids: Vec<&str> = cue_hits.hits.iter().map(|hit| hit.id.as_str()).collect();
    assert!(cue_hit_ids.contains(&hit.id.as_str()));
    assert!(!cue_hit_ids.contains(&target.id.as_str()), "the target shares no word with the cue");
    // ... is no seed fact's source ...
    let mut seeds: Vec<String> = coord
        .facts_nearest(&h, &FactProbe::Text("Bruno Petrov".to_string()), 10)
        .expect("facts_nearest")
        .into_iter()
        .map(|m| m.source_drawer_id)
        .collect();
    seeds.extend(
        coord
            .facts_matching_text(&h, "Bruno Petrov", 10)
            .expect("facts_matching_text")
            .into_iter()
            .map(|m| m.source_drawer_id),
    );
    assert!(!seeds.is_empty() && seeds.iter().all(|s| *s == hit.id));
    // ... and has no tunnel.
    let tunnels = coord.all_active_tunnels(&h).expect("tunnels");
    assert!(tunnels.iter().all(|t| t.source_drawer_id.as_deref() != Some(target.id.as_str())
        && t.target_drawer_id.as_deref() != Some(target.id.as_str())));
    // memories_for_fact_at, at the instant the recall below runs, names it first.
    let stated = coord.memories_for_fact_at(&h, &fact.id, 1, NOW + 10).expect("memories_for_fact_at");
    assert_eq!(stated.iter().map(|m| m.drawer_id.clone()).collect::<Vec<_>>(), vec![target.id.clone()]);

    let matches = run_scoped_recall(
        &coord, &h, "Bruno Petrov", "where is the kayak kept by the lake", "", Filter::Unconfirmed, 10,
        SCOPED_DEFAULT_SCOPE_HITS, SCOPED_DEFAULT_SEED_FACTS, 1, NOW + 10,
    )
    .expect("scoped recall");
    let source = |id: &str| matches.iter().find(|m| m.id == id).map(|m| m.source.clone());
    assert_eq!(source(&target.id).as_deref(), Some("fact-match"), "the target enters only through memories_for_facts_at");
    assert_eq!(
        source(&hit.id).as_deref(),
        Some("hit"),
        "a cue hit keeps its first route though it is also the fact's source"
    );
    assert!(source(&outsider.id).is_none(), "the outsider is not the fact's best memory and never enters");
}
