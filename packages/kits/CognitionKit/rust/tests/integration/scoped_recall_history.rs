//! Scoped-recall history gate over a file-backed SQLite estate: a person's
//! whole tunnelled history (513 children) joins the scope. Twin of Swift
//! `wholeTunnelledHistoryJoinsTheScope`. In the integration group because it
//! opens a real database file and its vector sidecar.

use std::sync::Arc;

use cognition_kit::scoped_recall::{
    run_scoped_recall, SCOPED_DEFAULT_FACT_MATCHES, SCOPED_DEFAULT_SCOPE_HITS, SCOPED_DEFAULT_SEED_FACTS,
};
use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::coordinator::EstateCoordinator;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use locus_kit::filter::Filter;
use locus_kit::frames::TunnelCaptureFrame;

use crate::support::attached_corpus::attached_corpus;
use crate::support::flat_provider::FlatProvider;
use crate::scoped_frame::frame;

const NOW: i64 = 1_700_000_000;

/// A fresh directory under the system temp directory for one file-backed
/// estate, removed with its database, WAL and vector sidecar on drop, so a
/// failed assertion leaves no files behind.
struct ScratchDir(std::path::PathBuf);

impl ScratchDir {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("ck_scoped_recall_{}", uuid::Uuid::new_v4().simple()));
        std::fs::create_dir(&dir).expect("scratch directory");
        ScratchDir(dir)
    }

    fn database(&self) -> String {
        self.0.join("estate.sqlite").to_string_lossy().into_owned()
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

// The 513 children of the batch capture all join the scope: the far-end cap
// is SCOPED_TUNNEL_CAP.
#[test]
fn a_persons_whole_tunnelled_history_joins_the_scope() {
    // The Swift twin scripts its reads (no capture, no index); Rust files real
    // drawers in a SQLite estate with batch capture and one corpus reindex.
    // SQLite avoids the InMemoryStorage whole-state transaction snapshots that
    // make coverage folding costly across this many captures
    // (LocusKit/rust/src/drawer_store_inmemory.rs:1266;
    // PersistenceKit/rust/src/inmemory.rs:813).
    // The estate is a file in a scratch directory, not ":memory:": the attached
    // corpus shares the estate's storage, and its vector store writes a sidecar
    // beside the database path (`VectorStore::default_sidecar_path`), which for
    // ":memory:" is a file in the working directory. All 513 children still
    // compete in the question's ranked corpus recall.
    let scratch = ScratchDir::new();
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn locus_kit::drawer_store::DrawerStore> =
        Arc::new(SqliteDrawerStore::from_path(&scratch.database(), NOW, None, 0.0).expect("drawer store"));
    let h = coord.open(store, OwnerCredentials::new("owner"), 0, 100).expect("open");
    // The cue hit is the person's profile; every exchange of their history
    // is a child tunnelled to it. The answer is at index 512, the last of 513
    // children, so the scope must hold more than 512 far-ends.
    // Twin of the Swift `wholeTunnelledHistoryJoinsTheScope`.
    let profile = coord.capture(&h, frame("Profile of Kanoa Manu, user 00"), NOW).expect("capture");
    let frames = (0..513i64).map(|i| {
        let text = if i == 512 {
            "we hosted a board game night with friends".to_string()
        } else {
            format!("exchange {i} about the weather and work")
        };
        let mut child = frame(&text);
        // Batch capture has one write clock; retain each child's filing and
        // event instants independently of that clock.
        child.capture_date = Some(NOW + 1 + i);
        child.event_time = Some(NOW + 1 + i);
        child
    }).collect();
    let children = coord.capture_batch(&h, frames, NOW + 1).expect("capture batch");
    let answer = children[512].id.clone();
    for (i, child) in (0..513i64).zip(&children) {
        let mut tunnel = TunnelCaptureFrame::new("w", "r", "w", "r", "parent", "scoped-recall-tests");
        tunnel.source_drawer_id = Some(child.id.clone());
        tunnel.target_drawer_id = Some(profile.id.clone());
        tunnel.kind = locus_kit::tunnel_operational::TunnelKind::Parent;
        coord.capture_tunnel(&h, tunnel, NOW + 1 + i).expect("tunnel");
    }
    // Another person's exchange answers the question better and has no
    // tunnel to this profile.
    let outsider = coord
        .capture(&h, frame("board game night with friends, board game night"), NOW + 700)
        .expect("capture");
    // One reindex over the estate's active drawers publishes every record's
    // lexical and vector lanes, without indexing each growing prefix.
    let corpus = attached_corpus(&coord, &h, vec![EmbeddingModelConfig::Pretrained { provider: Box::new(FlatProvider) }]);
    corpus.reindex(NOW).expect("reindex");
    coord.register_corpus(&h, corpus).expect("register the attached corpus");

    let matches = run_scoped_recall(
        &coord, &h, "Kanoa Manu", "board game night with friends", "", Filter::Unconfirmed, 10,
        SCOPED_DEFAULT_SCOPE_HITS, SCOPED_DEFAULT_SEED_FACTS, SCOPED_DEFAULT_FACT_MATCHES, NOW + 800,
    )
    .expect("scoped recall");
    let ids: Vec<String> = matches.iter().map(|m| m.id.clone()).collect();
    assert_eq!(ids.first(), Some(&answer), "the person's own exchange is found inside their whole history");
    assert!(!ids.contains(&outsider.id), "another person's history never enters the scope");
}
