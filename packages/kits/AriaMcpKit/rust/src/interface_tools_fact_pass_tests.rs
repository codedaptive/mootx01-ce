// codechi:test rit
// interface_tools_fact_pass_tests.rs
//
// The two AriaMcpKit fact-pass seams that no public entry point exercises
// alone: the paged reindex fact pass `run_fact_vector_pass`, which takes the
// coordinator lock once per page, and the background fact pass's body,
// `drive_fact_vector_pass`. The test of the JSON import tail that spawns that
// pass on a thread, which reads a seed from a real file, lives in
// tests/integration/fact_pass_json_import_tests.rs. Both take the estate,
// encoder spec and row-count fixtures from tests/support/fact_pass_fixtures.rs.
//
// Failure modes pinned:
//   1. `run_fact_vector_pass` walks every page of retired holders (deleting
//      their rows) and every page of owed facts (writing theirs) when a page
//      holds one fact.
//   2. A tail arriving while a pass runs (`begin_fact_vector_pass` returning
//      `None`) makes the pass walk the debt again, paying a fact filed behind
//      its cursor.
//   3. `close` drops the pass and its span, and a pass that outlives a close
//      and a reopen writes nothing on its next walk and leaves the reopened
//      estate's own pass alone.
//   4. A pass ended between two pages of the retired-holder sweep sweeps no
//      further page, and one ended between two pages of the owed-fact encode
//      writes no further page: the per-page serial checks after the first.
//
// 2, 3 and 4 run the thread's body, `drive_fact_vector_pass`, on the test
// thread, and act between two pages through its `between_pages` callback:
// each page holds the coordinator lock, so a gated encoder would hold the
// lock the second tail and `close` need, and a real thread cannot be stopped
// at a chosen point between pages.

use std::sync::{Arc, Mutex};

use corpus_kit::encoder::{EncoderError, EncoderModelSpec, SpanEncoder};
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use locus_kit::kg_fact::KGFact;

use super::drive_fact_vector_pass::drive_fact_vector_pass;
use super::fact_pass_page::FactPassPage;
use super::run_fact_vector_pass::run_fact_vector_pass;

#[path = "../tests/support/fact_pass_fixtures.rs"]
mod fixtures;
use fixtures::{provision, row_count, spec, vector, NOW};

/// Deterministic 4-dim encoder, the rule of the GeniusLocusKit fixtures.
struct StubEncoder(EncoderModelSpec);

impl SpanEncoder for StubEncoder {
    fn spec(&self) -> &EncoderModelSpec {
        &self.0
    }
    fn encode_query(&self, text: &str) -> Result<Vec<f32>, EncoderError> {
        Ok(vector(text))
    }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        Ok(spans.iter().map(|s| vector(s)).collect())
    }
}

fn file(coord: &EstateCoordinator, h: &EstateHandle, id: &str, subject: &str) {
    coord
        .add_kg_fact_with_id_and_origin(
            h,
            id,
            subject,
            "is owned by",
            "the beta team",
            "",
            &locus_kit::kg_fact::KGFactOrigin::default(),
            NOW,
        )
        .expect("file fact");
}

#[test]
fn run_fact_vector_pass_walks_every_page_of_holders_and_owed_facts() {
    let (mut coord, h, store, vectors) = provision();
    // Three facts owed (filed with no encoder).
    for id in ["owed-1", "owed-2", "owed-3"] {
        file(&coord, &h, id, "gamma");
    }
    // Two retired holders: paid inline, then retired through the store,
    // which cannot reach the vector store, so their rows remain.
    coord.register_span_encoder(&h, Arc::new(StubEncoder(spec())));
    for id in ["held-1", "held-2"] {
        file(&coord, &h, id, "alpha project");
        assert_eq!(row_count(&vectors, id), 2);
        store.withdraw_kg_fact(id, "test", None, NOW).expect("withdraw");
    }
    // One fact per page, so both walks must cross several pages.
    coord.provision_encoder_batch(&h, 1).expect("encoder_batch");
    let coord = Arc::new(Mutex::new(coord));

    let encoded = run_fact_vector_pass(&coord, &h, NOW, None, &|_| {}).expect("fact pass");

    // The guards: a walk that stopped after its first page leaves two owed
    // facts unpaid (encoded == 1, debt == 2) or one holder unswept
    // (holders == 1, rows remain).
    assert_eq!(encoded, 3, "every owed fact on every page is paid");
    let guard = coord.lock().unwrap();
    let estate = guard.estate_for(&h).unwrap();
    assert_eq!(estate.count_fact_vector_debt().unwrap(), 0);
    assert_eq!(estate.count_retired_fact_vector_holders().unwrap(), 0);
    for id in ["owed-1", "owed-2", "owed-3"] {
        assert_eq!(row_count(&vectors, id), 2, "{id}: paid");
    }
    for id in ["held-1", "held-2"] {
        assert_eq!(row_count(&vectors, id), 0, "{id}: swept");
    }
}

/// File an owed fact straight into the drawer store: no inline encode, so it
/// stays owed whatever encoder is registered.
fn file_owed_in_store(store: &Arc<dyn DrawerStore>, id: &str, subject: &str) {
    store
        .add_kg_fact(&KGFact::new(
            id.to_string(),
            subject.to_string(),
            "is owned by".to_string(),
            "the beta team".to_string(),
            String::new(),
            NOW,
        ))
        .expect("add fact");
}

#[test]
fn a_tail_arriving_while_the_pass_runs_makes_it_walk_the_debt_again() {
    let (mut coord, h, store, vectors) = provision();
    // Filed with no encoder, so owed. Its id sorts after the fact filed
    // later, so the first walk's cursor never reaches that one.
    file(&coord, &h, "fact-z-first", "gamma");
    coord.register_span_encoder(&h, Arc::new(StubEncoder(spec())));
    let coord = Arc::new(Mutex::new(coord));
    let serial = coord.lock().unwrap().begin_fact_vector_pass(&h).expect("no pass runs yet");

    // After the first walk's first encode page (which paid "fact-z-first"),
    // a later import files a fact behind the cursor and its tail asks for a
    // pass while this one is still registered: no second pass starts.
    let tail_arrived = std::cell::Cell::new(false);
    let second_tail = |page: FactPassPage| {
        if page != FactPassPage::Encode || tail_arrived.replace(true) {
            return;
        }
        assert_eq!(row_count(&vectors, "fact-z-first"), 2, "precondition: the first page paid it");
        file_owed_in_store(&store, "fact-a-second", "second subject");
        assert!(
            coord.lock().unwrap().begin_fact_vector_pass(&h).is_none(),
            "a running pass is marked, not doubled"
        );
    };
    drive_fact_vector_pass(&coord, &h, NOW, serial, &second_tail);
    assert!(tail_arrived.get(), "precondition: the second tail arrived mid-walk");

    // The guard: the second tail marks the running pass (`running.rerun =
    // true`). Without the mark `fact_vector_pass_should_rerun` ends the pass
    // after its first walk, whose cursor is already past this fact, and it
    // keeps no rows.
    assert_eq!(row_count(&vectors, "fact-a-second"), 2, "the rerun walk pays it");
    let guard = coord.lock().unwrap();
    assert!(!guard.derived_rebuild_active(&h), "the span closes after the rerun");
    assert!(!guard.fact_vector_pass_is_current(&h, serial), "the finished pass dropped its entry");
}

#[test]
fn a_pass_that_outlives_a_close_and_reopen_writes_nothing_and_leaves_the_new_pass_alone() {
    let (mut coord, h, store, vectors) = provision();
    let old = coord.begin_fact_vector_pass(&h).expect("no pass runs yet");
    assert!(coord.derived_rebuild_active(&h), "precondition: the pass's span is open");

    coord.close(&h).expect("close");

    // The guard for the close path: `close` removes the entry
    // (`fact_vector_passes.remove`). Without it the old serial is still
    // current here, and the reopened estate's `begin_fact_vector_pass` below
    // finds a pass running and returns `None`.
    assert!(!coord.fact_vector_pass_is_current(&h, old), "close drops the pass");
    assert!(!coord.derived_rebuild_active(&h), "close drops the span");

    // Reopen the same estate into the same coordinator (the handle is equal
    // across reopens), give it its vector store back, and leave it one owed
    // fact, filed before the encoder is registered.
    let reopened = coord
        .open(Arc::clone(&store), OwnerCredentials::new("owner-fact-pass"), 1, 10)
        .expect("reopen");
    assert_eq!(reopened, h, "precondition: handles are equal across reopens");
    coord.register_vector_store(&h, Arc::clone(&vectors));
    file(&coord, &h, "fact-after-reopen", "gamma");
    coord.register_span_encoder(&h, Arc::new(StubEncoder(spec())));
    let new = coord.begin_fact_vector_pass(&h).expect("the reopened estate starts its own pass");
    assert_ne!(new, old);
    let coord = Arc::new(Mutex::new(coord));

    // The old thread's next walk, which ends it. The guard for the serial
    // check before the encoder load: the walk
    // reads `fact_vector_pass_is_current` before each page and ends when its
    // serial is not the registered one. Without the check the old thread
    // walks the reopened estate's debt and pays this fact.
    drive_fact_vector_pass(&coord, &h, NOW, old, &|_| {});
    assert_eq!(row_count(&vectors, "fact-after-reopen"), 0, "the stale pass writes nothing");
    {
        let guard = coord.lock().unwrap();
        assert!(guard.fact_vector_pass_is_current(&h, new), "the new pass's entry is untouched");
        assert!(guard.derived_rebuild_active(&h), "the new pass's span is untouched");
    }

    // The new pass pays the fact and ends.
    drive_fact_vector_pass(&coord, &h, NOW, new, &|_| {});
    assert_eq!(row_count(&vectors, "fact-after-reopen"), 2);
    assert!(!coord.lock().unwrap().fact_vector_pass_is_current(&h, new), "the new pass ended");
    assert!(!coord.lock().unwrap().derived_rebuild_active(&h));
}

#[test]
fn a_pass_ended_between_two_sweep_pages_sweeps_no_further_page() {
    let (mut coord, h, store, vectors) = provision();
    // Two retired holders: paid inline, then retired through the store,
    // which cannot reach the vector store, so their rows remain. One fact
    // per page, so the sweep crosses two pages.
    coord.register_span_encoder(&h, Arc::new(StubEncoder(spec())));
    for id in ["held-1", "held-2"] {
        file(&coord, &h, id, "alpha project");
        store.withdraw_kg_fact(id, "test", None, NOW).expect("withdraw");
    }
    // And one owed fact, filed straight into the store.
    file_owed_in_store(&store, "owed-after-sweep", "gamma");
    coord.provision_encoder_batch(&h, 1).expect("encoder_batch");
    let coord = Arc::new(Mutex::new(coord));
    let serial = coord.lock().unwrap().begin_fact_vector_pass(&h).expect("no pass runs yet");

    // After the first sweep page, the pass is ended (its entry dropped, as
    // `close` drops it) while the estate stays open with its vector store,
    // so every later page could still write.
    let ended = std::cell::Cell::new(false);
    let end_after_first_sweep_page = |page: FactPassPage| {
        if page == FactPassPage::Sweep && !ended.replace(true) {
            assert_eq!(row_count(&vectors, "held-1"), 0, "precondition: the first page swept held-1");
            assert!(!coord.lock().unwrap().fact_vector_pass_should_rerun(&h, serial));
        }
    };
    drive_fact_vector_pass(&coord, &h, NOW, serial, &end_after_first_sweep_page);
    assert!(ended.get(), "precondition: the sweep crossed a page");

    // The guard for the sweep-page check: the sweep loop reads
    // `fact_vector_pass_is_current` before each page and returns when the
    // serial is not the registered pass. Without it the second sweep page
    // deletes held-2's rows.
    assert_eq!(row_count(&vectors, "held-2"), 2, "the ended pass swept no further page");
    assert_eq!(row_count(&vectors, "owed-after-sweep"), 0, "nor encoded any page");
}

#[test]
fn a_pass_ended_between_two_encode_pages_writes_no_further_page() {
    let (mut coord, h, store, vectors) = provision();
    coord.register_span_encoder(&h, Arc::new(StubEncoder(spec())));
    // Two owed facts, filed straight into the store; one fact per page, so
    // the encode crosses two pages. No retired holder, so the sweep reads
    // one empty page and calls no callback.
    file_owed_in_store(&store, "owed-page-1", "gamma");
    file_owed_in_store(&store, "owed-page-2", "gamma");
    coord.provision_encoder_batch(&h, 1).expect("encoder_batch");
    let coord = Arc::new(Mutex::new(coord));
    let serial = coord.lock().unwrap().begin_fact_vector_pass(&h).expect("no pass runs yet");

    let ended = std::cell::Cell::new(false);
    let end_after_first_encode_page = |page: FactPassPage| {
        assert_eq!(page, FactPassPage::Encode, "precondition: no sweep page precedes");
        if !ended.replace(true) {
            assert_eq!(row_count(&vectors, "owed-page-1"), 2, "precondition: the first page paid it");
            assert!(!coord.lock().unwrap().fact_vector_pass_should_rerun(&h, serial));
        }
    };
    drive_fact_vector_pass(&coord, &h, NOW, serial, &end_after_first_encode_page);
    assert!(ended.get(), "precondition: the encode crossed a page");

    // The guard for the encode-page check: the encode loop reads
    // `fact_vector_pass_is_current` before each page and returns when the
    // serial is not the registered pass. Without it the second page pays
    // owed-page-2.
    assert_eq!(row_count(&vectors, "owed-page-2"), 0, "the ended pass wrote no further page");
    assert_eq!(coord.lock().unwrap().estate_for(&h).unwrap().count_fact_vector_debt().unwrap(), 1);
}
