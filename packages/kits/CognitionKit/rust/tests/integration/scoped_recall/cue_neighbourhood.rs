//! The question is searched only inside the cue's neighbourhood.

use std::sync::Arc;

use cognition_kit::scoped_recall::{
    run_scoped_recall, SCOPED_DEFAULT_FACT_MATCHES, SCOPED_DEFAULT_SCOPE_HITS, SCOPED_DEFAULT_SEED_FACTS,
};
use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::coordinator::EstateCoordinator;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use locus_kit::filter::Filter;
use locus_kit::kg_fact::{KGFactExtractionMetadata, KGFactOrigin};
use locus_kit::frames::TunnelCaptureFrame;

use crate::support::attached_corpus::attached_corpus;
use crate::support::flat_provider::FlatProvider;
use crate::scoped_frame::frame;

use super::support::NOW;

#[test]
fn the_question_is_searched_only_inside_the_cues_neighbourhood() {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn locus_kit::drawer_store::DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let h = coord.open(store, OwnerCredentials::new("owner"), 0, 100).expect("open");
    let corpus = attached_corpus(&coord, &h, vec![EmbeddingModelConfig::Pretrained { provider: Box::new(FlatProvider) }]);
    let capture = |content: &str, at: i64| {
        let d = coord.capture(&h, frame(content), at).expect("capture");
        corpus.index_content(&d.id, NOW).expect("index");
        d
    };
    // The cue hit: names Bruno Petrov and answers the question.
    let hit = capture("Bruno Petrov said the aunt email address is aunt@example.com", NOW);
    // The neighbour: no cue word, answers the question, tunnelled to the hit.
    let neighbour = capture("the aunt email address changed to aunt.new@example.com", NOW + 1);
    // The outsider: answers the question best of all, no cue, no tunnel.
    let outsider = capture("aunt email address aunt email address aunt email address", NOW + 2);
    // The fact source: no cue word, no tunnel, answers the question; a fact
    // about a subject carrying the cue points back at it. With no span
    // encoder the cue reaches the fact through the BM25 read over its search
    // projection, which an extracted fact carries (subject, predicate and
    // object tokens).
    let fact_source = capture("her aunt email address is listed as aunt.card@example.com", NOW + 3);
    let origin = KGFactOrigin { added_by: "scoped-recall-tests".to_string(), ..KGFactOrigin::default() };
    let extraction = KGFactExtractionMetadata {
        evidence_start: 0,
        evidence_end: 0,
        evidence_start_utf8_byte: 0,
        evidence_end_utf8_byte: 0,
        search_projection: "Bruno Petrov's Aunt email aunt.card@example.com".to_string(),
        search_projection_version: "scoped-recall-tests-v1".to_string(),
        ..KGFactExtractionMetadata::default()
    };
    coord
        .add_kg_fact_with_id_origin_and_extraction(
            &h, &uuid::Uuid::new_v4().to_string(), "Bruno Petrov's Aunt", "email",
            "aunt.card@example.com", &fact_source.id, &origin, &extraction, NOW + 4,
        )
        .expect("fact");
    let mut tunnel = TunnelCaptureFrame::new("w", "r", "w", "r", "relates", "scoped-recall-tests");
    tunnel.source_drawer_id = Some(hit.id.clone());
    tunnel.target_drawer_id = Some(neighbour.id.clone());
    coord.capture_tunnel(&h, tunnel, NOW + 3).expect("tunnel");
    coord.register_corpus(&h, corpus).expect("register the attached corpus");

    let matches = run_scoped_recall(
        &coord, &h, "Bruno Petrov", "aunt email address", "", Filter::Unconfirmed, 10,
        SCOPED_DEFAULT_SCOPE_HITS, SCOPED_DEFAULT_SEED_FACTS, SCOPED_DEFAULT_FACT_MATCHES, NOW + 10,
    )
    .expect("scoped recall");
    let mut ids: Vec<String> = matches.iter().map(|m| m.id.clone()).collect();
    ids.sort();
    let mut want = vec![hit.id.clone(), neighbour.id.clone(), fact_source.id.clone()];
    want.sort();
    assert_eq!(ids, want, "the scope is the cue hit, its tunnelled neighbour and the source of the cue's fact");
    assert!(!ids.contains(&outsider.id), "the best-matching outsider never enters the scope");
    let source = |id: &str| matches.iter().find(|m| m.id == id).map(|m| m.source.clone());
    assert_eq!(source(&hit.id).as_deref(), Some("hit"));
    assert_eq!(source(&neighbour.id).as_deref(), Some("tunnel"));
    assert_eq!(source(&fact_source.id).as_deref(), Some("fact"));
    assert!(matches.iter().all(|m| !m.content.is_empty()), "matches carry their bodies");

    // A cue that finds neither a hit nor a fact yields an empty result, not
    // the estate.
    let none = run_scoped_recall(
        &coord, &h, "zzqx nonexistent", "aunt email address", "", Filter::Unconfirmed, 10,
        SCOPED_DEFAULT_SCOPE_HITS, SCOPED_DEFAULT_SEED_FACTS, SCOPED_DEFAULT_FACT_MATCHES, NOW + 10,
    )
    .expect("scoped recall");
    assert!(none.is_empty());
}
