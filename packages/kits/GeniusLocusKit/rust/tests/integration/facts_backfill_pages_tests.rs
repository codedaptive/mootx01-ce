use std::sync::Arc;

use genius_locus_kit::brain::duty_queue::{DutyClaim, DutyKind};
use genius_locus_kit::intake::set_facts_backfill_page_size_for_testing;
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;

use crate::duty_lock_split_support::settle_census_audit_cursor;

const NOW: i64 = 1_790_000_300_000;

const CONTENTS: [&str; 5] = [
    "Sanjay loves painting in Brazil and runs marathons in Rio.",
    "Priya reviewed the Geneva contract with Sarah.",
    "Maria manages the Falcon deployment in London.",
    "Tomas visited Berlin with Anna last spring.",
    "Kenji leads the Orion project in Tokyo.",
];

#[test]
fn facts_backfill_pass_commits_one_page_per_drain() {
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let mut coord = EstateCoordinator::new();
    let handle = coord.open(store, OwnerCredentials::new("facts-pages"), 0, 100).unwrap();
    let mut ids = Vec::new();
    for content in CONTENTS {
        let frame = CaptureFrame::new(content, CaptureChannel::Typed, "facts-pages", LatticeAnchor::udc("000"), "facts-pages", "test-v1");
        let drawer = coord.capture(&handle, frame, NOW).unwrap();
        let estate = coord.estate_for(&handle).unwrap();
        assert!(estate.drawer_by_id(&drawer.id).unwrap().unwrap().ssc_facts.is_some(), "fixture content anchors facts: {content}");
        estate.set_ssc_facts_at(&drawer.id, None, NOW).unwrap();
        ids.push(drawer.id);
    }

    set_facts_backfill_page_size_for_testing(Some(2));
    assert!(coord.enqueue_duty(&handle, DutyKind::FactsBackfill, NOW).unwrap());
    let first = coord.drain_duty(&handle, DutyKind::FactsBackfill, NOW).unwrap();
    let rest = coord.pay_duty_until_settled(&handle, DutyKind::FactsBackfill, NOW).unwrap().units_paid;
    let debt = coord.duty_debt_at(&handle, DutyKind::FactsBackfill, NOW).unwrap();
    set_facts_backfill_page_size_for_testing(None);
    let estate = coord.estate_for(&handle).unwrap();
    let written = ids.iter().filter(|id| estate.drawer_by_id(id).unwrap().unwrap().ssc_facts.is_some()).count();

    for (name, holds) in [
        ("first drain pays only the first page", first.units_paid == 2),
        ("first drain leaves the pass owed", first.remaining_debt == 1),
        ("the settle loop pays the rest", first.units_paid + rest == 5),
        ("the pass ends with no debt", debt == 0),
        ("every drawer carries facts", written == 5),
    ] { assert!(holds, "{name}"); }
}

#[test]
fn facts_backfill_settles_past_a_page_that_owes_nothing() {
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let mut coord = EstateCoordinator::new();
    let handle = coord.open(store, OwnerCredentials::new("facts-pages"), 0, 100).unwrap();
    let mut ids = Vec::new();
    for content in CONTENTS {
        let frame = CaptureFrame::new(content, CaptureChannel::Typed, "facts-pages", LatticeAnchor::udc("000"), "facts-pages", "test-v1");
        ids.push(coord.capture(&handle, frame, NOW).unwrap().id);
    }
    ids.sort();
    let estate = coord.estate_for(&handle).unwrap();
    for id in &ids[2..] {
        estate.set_ssc_facts_at(id, None, NOW).unwrap();
    }
    settle_census_audit_cursor(&coord, &handle);

    set_facts_backfill_page_size_for_testing(Some(2));
    assert!(coord.enqueue_duty(&handle, DutyKind::FactsBackfill, NOW).unwrap());
    let paid = coord.pay_duty_until_settled(&handle, DutyKind::FactsBackfill, NOW).unwrap().units_paid;
    let debt = coord.duty_debt_at(&handle, DutyKind::FactsBackfill, NOW).unwrap();
    set_facts_backfill_page_size_for_testing(None);

    for (name, holds) in [
        ("the settle loop pays the three owed drawers", paid == 3),
        ("the pass ends with no debt", debt == 0),
    ] { assert!(holds, "{name}"); }
}

#[test]
fn facts_backfill_yield_at_settle_reports_the_pass_still_owed() {
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let mut coord = EstateCoordinator::new();
    let handle = coord.open(store, OwnerCredentials::new("facts-pages"), 0, 100).unwrap();
    for content in CONTENTS {
        let frame = CaptureFrame::new(content, CaptureChannel::Typed, "facts-pages", LatticeAnchor::udc("000"), "facts-pages", "test-v1");
        let drawer = coord.capture(&handle, frame, NOW).unwrap();
        coord.estate_for(&handle).unwrap().set_ssc_facts_at(&drawer.id, None, NOW).unwrap();
    }

    set_facts_backfill_page_size_for_testing(Some(2));
    assert!(coord.enqueue_duty(&handle, DutyKind::FactsBackfill, NOW).unwrap());
    let work = match coord.claim_duty(&handle, DutyKind::FactsBackfill, NOW).unwrap() {
        DutyClaim::Work(work) => work,
        DutyClaim::Settled(_) => panic!("expected claimed work"),
    };
    let gate = coord.foreground_gate();
    let output = work.run(&gate);
    let ticket = gate.enter();
    let report = coord.commit_duty(&handle, output, NOW).unwrap();
    drop(ticket);
    set_facts_backfill_page_size_for_testing(None);

    for (name, holds) in [
        ("the page is paid", report.units_paid == 2),
        ("the yielded settle reports the pass still owed", report.remaining_debt == 1),
    ] { assert!(holds, "{name}"); }
}
