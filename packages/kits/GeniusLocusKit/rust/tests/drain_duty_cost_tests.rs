// codechi:test rit
//! The post-import drain pays each derived-signal duty in work that grows
//! with the estate, not with the estate times the number of batches:
//! - the attached content source resolves a batch of ids in one drawer query
//!   per chunk, not one query per id;
//! - a room whose topic build is refused pays nothing, so the settle loop
//!   ends, and the owed rooms after it are still built;
//! - the room-topics and wing-lexicon drains read each room's or wing's
//!   drawers a bounded number of times over the whole drain: the census is
//!   counted once and settled scope by scope, never recounted per batch.
//! Twin of Swift `DrainDutyCostTests`.

use std::sync::Arc;

use corpus_kit::content::CorpusContentSource;
use crate::attached_corpus::{attached_corpus, register_attached};
use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::intake::LocusDrawerContentSource;
use genius_locus_kit::test_support::{CountingStorage, DrawerReads};
use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use uuid::Uuid;

const NOW: i64 = 1_790_000_100_000;

/// `_scratch` is declared last so it drops after the coordinator and the
/// storage: the estate's directory, with its `-wal` / `-shm` and drain lease,
/// goes when the test ends, pass or fail.
struct Env { coordinator: EstateCoordinator, handle: EstateHandle, reads: Arc<DrawerReads>, _scratch: crate::scratch::ScratchDir }

fn env() -> Env {
    let mut coordinator = EstateCoordinator::new();
    let reads = Arc::new(DrawerReads::default());
    // A directory of its own: an estate's drain lease sits beside its
    // database, and one in the temp root would be shared by every process.
    let scratch = crate::scratch::ScratchDir::new("drain-duty-cost");
    let path = scratch.join("estate.sqlite");
    let inner: Arc<dyn Storage> = Arc::new(persistence_kit::SqliteStorage::new(EstateConfiguration::new(Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.display().to_string(), busy_timeout_secs: 5.0 })).unwrap());
    let backing: Arc<dyn Storage> = Arc::new(CountingStorage { inner, reads: reads.clone() });
    let estate: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::with_dyn_storage(backing.clone(), NOW, None).unwrap());
    let handle = coordinator.open(estate, OwnerCredentials::new("drain-duty-cost"), 0, 100).unwrap();
    let corpus = attached_corpus(&coordinator, &handle, vec![EmbeddingModelConfig::Deterministic]);
    backing.migrate(&corpus_kit_providers::wing_lexicon_store::WingLexiconStore::payload_schema_declaration()).unwrap();
    register_attached(&mut coordinator, &handle, corpus);
    Env { coordinator, handle, reads, _scratch: scratch }
}

/// Capture `texts` into `wing`/`room` as one batch, index each in the
/// attached corpus, and re-bin the room so its drawers sit in chests (the
/// topic cohort reads chest drawers only).
fn file(env: &mut Env, wing: &str, room: &str, texts: &[String]) -> Vec<String> {
    let frames = texts.iter().map(|t| {
        let mut frame = CaptureFrame::new(t, CaptureChannel::Typed, room, LatticeAnchor::udc("100"), "drain-duty-cost", "deterministic");
        frame.wing = Some(wing.into());
        frame
    }).collect();
    // Drain cohorts consume the source bodies, not SSC enrichment. The
    // registered source-mutation observer still folds the wing lexicon.
    let drawers = env.coordinator.estate_for(&env.handle).unwrap().capture_batch(frames, NOW).unwrap();
    let corpus = env.coordinator.corpus_for(&env.handle).unwrap();
    for drawer in &drawers {
        assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer {} must index", drawer.id);
    }
    env.coordinator.estate_for(&env.handle).unwrap().rebin_room(wing, room, NOW).unwrap();
    drawers.into_iter().map(|d| d.id).collect()
}

fn texts(prefix: &str, count: usize) -> Vec<String> {
    (0..count).map(|i| format!("{prefix} harbour ferry {prefix}tide timetable {i} {prefix}crossing")).collect()
}

/// Pay `kind` until settled; a loop past `cap` batches is a loop that does
/// not end, failed rather than hung.
fn settle(env: &mut Env, kind: DutyKind, cap: usize) -> usize {
    let mut batches = 0usize;
    env.coordinator.pay_duty_until_settled_with(&env.handle, kind, NOW, |_| {
        batches += 1;
        assert!(batches <= cap, "{kind:?}: the settle loop ran {batches} batches and does not end");
    }).unwrap().units_paid
}

#[test]
fn locus_source_resolves_a_batch_in_one_drawer_query() {
    let mut env = env();
    let ids = file(&mut env, "batch", "notes", &texts("batch", 50));
    let source = LocusDrawerContentSource::new(env.coordinator.estate_for(&env.handle).unwrap().clone());
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut records = None;
    let (calls, _) = env.reads.measure(|| { records = Some(source.records_for(&refs).unwrap()); });
    let records = records.unwrap();
    assert_eq!(calls, 1, "fifty ids are one drawer query, not one query per id");
    assert_eq!(records.len(), 50);
    for id in &ids {
        assert_eq!(records.get(id), source.record(id).unwrap().as_ref(), "the batch answers what the single read answers");
    }
}

#[test]
fn a_refused_room_pays_nothing_and_the_rooms_after_it_are_built() {
    let mut env = env();
    // No letters or digits: the room's topic vocabulary is empty and its
    // build is refused every time it is attempted.
    file(&mut env, "rooms", "blank", &["!!! ???".to_string(), "... ---".to_string(), "*** ###".to_string()]);
    file(&mut env, "rooms", "alpha", &texts("alpha", 3));
    file(&mut env, "rooms", "beta", &texts("beta", 3));
    assert_eq!(env.coordinator.duty_debt_at(&env.handle, DutyKind::RoomTopics, NOW).unwrap(), 3);
    let paid = settle(&mut env, DutyKind::RoomTopics, 10);
    assert_eq!(paid, 2, "alpha and beta are built; the refused room pays nothing");
    assert_eq!(env.coordinator.duty_debt_at(&env.handle, DutyKind::RoomTopics, NOW).unwrap(), 1,
        "the refused room is still owed");
    assert_eq!(settle(&mut env, DutyKind::RoomTopics, 10), 0, "a second drain finds nothing it can build");
}

/// Drawer-table queries made by one room-topics drain of `rooms` rooms.
fn room_topic_drain_queries(rooms: usize) -> usize {
    let mut env = env();
    for room in 0..rooms { file(&mut env, "rooms", &format!("room-{room}"), &texts(&format!("r{room}"), 3)); }
    let mut paid = 0;
    let reads = env.reads.clone();
    let (calls, _) = reads.measure(|| { paid = settle(&mut env, DutyKind::RoomTopics, rooms + 1); });
    assert_eq!(paid, rooms, "every room is built");
    assert_eq!(env.coordinator.duty_debt_at(&env.handle, DutyKind::RoomTopics, NOW).unwrap(), 0);
    calls
}

#[test]
fn room_topic_drain_reads_each_room_a_bounded_number_of_times() {
    // A room read is one drawer query per parent (the room and each chest),
    // so the bound is per room of the small drain, not a fixed query count:
    // tripling the rooms at most triples the queries. A census recounted per
    // batch made it grow with rooms squared.
    let four = room_topic_drain_queries(4);
    let twelve = room_topic_drain_queries(12);
    assert!(twelve <= 3 * four, "4 rooms: {four} drawer queries, 12 rooms: {twelve}; the drain must grow with the rooms, not their square");
}

/// Drawer-table queries made by one wing-lexicon drain of `wings` wings.
fn wing_lexicon_drain_queries(wings: usize) -> usize {
    let mut env = env();
    for wing in 0..wings { file(&mut env, &format!("wing-{wing}"), "notes", &texts(&format!("w{wing}"), 3)); }
    let mut paid = 0;
    let reads = env.reads.clone();
    let (calls, _) = reads.measure(|| { paid = settle(&mut env, DutyKind::WingLexicon, wings + 1); });
    assert_eq!(paid, wings, "every wing is built");
    assert_eq!(env.coordinator.duty_debt_at(&env.handle, DutyKind::WingLexicon, NOW).unwrap(), 0);
    calls
}

#[test]
fn wing_lexicon_drain_reads_each_wing_a_bounded_number_of_times() {
    // Tripling the wings at most triples the drawer queries; a census
    // recounted per batch made them grow with wings squared.
    let four = wing_lexicon_drain_queries(4);
    let twelve = wing_lexicon_drain_queries(12);
    assert!(twelve <= 3 * four, "4 wings: {four} drawer queries, 12 wings: {twelve}; the drain must grow with the wings, not their square");
}
