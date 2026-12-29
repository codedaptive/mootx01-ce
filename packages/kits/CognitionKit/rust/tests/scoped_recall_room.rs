// codechi:test rit
//! Scoped recall reports each match's room as the room DISPLAY NAME of the
//! drawer's parent node (`ScopedMatch.room`), `""` when the node store does
//! not hold that node (SPEC § 4.10). The recipe resolves names through
//! `EstateCoordinator::try_resolve_drawer_node_names`.
//!
//! Fixture: two drawers carry the cue and the question's words and are
//! indexed into the estate's attached zero-vector corpus, so the lexical lane
//! finds both. One is
//! captured into room "ledger"; the other is a copy of a captured drawer,
//! re-added under a fresh id and a parent node id the node store does not
//! hold (the orphan pattern of `connected_recall_room.rs`).

use std::sync::Arc;

use cognition_kit::scoped_recall::{
    run_scoped_recall, SCOPED_DEFAULT_FACT_MATCHES, SCOPED_DEFAULT_SCOPE_HITS, SCOPED_DEFAULT_SEED_FACTS,
};
use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::coordinator::EstateCoordinator;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::Filter;
use locus_kit::frames::CaptureFrame;
use uuid::Uuid;

use crate::support::attached_corpus::attached_corpus;
use crate::support::flat_provider::FlatProvider;

const NOW: i64 = 1_700_000_000;

/// A capture frame for `content` into `room` of wing "w".
fn frame(content: &str, room: &str) -> CaptureFrame {
    let mut f = CaptureFrame::new(
        content, CaptureChannel::Typed, room, LatticeAnchor::udc("0"), "scoped-room-tests", "test-embed-v1");
    f.wing = Some("w".to_string());
    f
}

#[test]
fn scoped_room_is_display_name() {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let h = coord.open(Arc::clone(&store), OwnerCredentials::new("owner"), 0, 100).expect("open");
    let corpus = attached_corpus(&coord, &h, vec![EmbeddingModelConfig::Pretrained { provider: Box::new(FlatProvider) }]);

    let named = coord
        .capture(&h, frame("Bruno Petrov said the aunt email address is aunt@example.com", "ledger"), NOW)
        .expect("capture");
    corpus.index_content(&named.id, NOW).expect("index");

    // The orphan: a copy re-added under a parent node id the store does not hold.
    let mut orphan = coord
        .capture(&h, frame("Bruno Petrov wrote the aunt email address down twice", "archive"), NOW + 1)
        .expect("capture");
    orphan.id = Uuid::from_u128(0x9001).to_string();
    orphan.lineage_id = Uuid::from_u128(0x9002);
    orphan.parent_node_id = Uuid::from_u128(0x9003).to_string();
    store.add_drawer(&orphan, NOW + 1).expect("add orphan");
    corpus.index_content(&orphan.id, NOW + 1).expect("index orphan");
    coord.register_corpus(&h, corpus).expect("register the attached corpus");

    let matches = run_scoped_recall(
        &coord, &h, "Bruno Petrov", "aunt email address", "", Filter::Unconfirmed, 10,
        SCOPED_DEFAULT_SCOPE_HITS, SCOPED_DEFAULT_SEED_FACTS, SCOPED_DEFAULT_FACT_MATCHES, NOW + 10,
    )
    .expect("scoped recall");

    let room = |id: &str| {
        matches
            .iter()
            .find(|m| m.id == id)
            .map(|m| m.room.clone())
            .unwrap_or_else(|| panic!("drawer {id} must be returned; got {matches:?}"))
    };
    assert_eq!(room(&named.id), "ledger", "a row in a named room carries its display name, not the node id");
    assert_eq!(room(&orphan.id), "", "a parent node the store does not hold has no name; room must be empty");
}
