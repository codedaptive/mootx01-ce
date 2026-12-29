// codechi:test rit
//! `DrawerStore::accept_kg_fact` clears the provisional
//! bit (operational bit 15) through `audit_gate::admit` (verb `mutate`) and
//! writes one sealed audit row; it refuses a fact that is absent or not
//! provisional, and the gate refuses a withdrawn one (`mutate` is a self-loop
//! only on the Cluster-A states: active, pending, contested, accepted).
//! `KGFactReviewState` reads the same bit.
use locus_kit::adjectives::{State, Trust};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::error::LocusKitError;
use locus_kit::fact_query::KGFactReviewState;
use locus_kit::kg_fact::KGFact;

const NOW: i64 = 1_700_000_100_000;
/// Every assigned operational axis set (bits 0–13), bit 14 (fact_vectors_indexed)
/// and bit 16 (is_judged_by_jev), so an accept that touched anything but bit 15
/// shows. Insert masks bit 14 off, so `stored` sets it afterwards the way the
/// span-encode duty does; insert keeps bit 16.
const OTHER_BITS: i64 = 2 | (1 << 4) | (4 << 7) | (6 << 10) | (1 << 13) | (1 << 14) | KGFact::JUDGED_BY_JEV_MASK;

fn fact(id: &str, operational: i64) -> KGFact {
    let mut fact = KGFact::new(id.into(), "Maya".into(), "age".into(), "34".into(), String::new(), 1_700_000_000_000);
    fact.operational_bitmap = operational;
    fact
}

/// Adds the fact, then sets bit 14 through `set_fact_vectors_indexed` when its
/// bitmap carries it: every insert masks that derived bit off.
fn stored(store: &InMemoryDrawerStore, fact: &KGFact) {
    store.add_kg_fact(fact).unwrap();
    if fact.operational_bitmap & KGFact::FACT_VECTORS_INDEXED_FLAG != 0 {
        store.set_fact_vectors_indexed(&fact.id, true).unwrap();
    }
}

fn row(id: &str) -> String {
    persistence_kit::row_key_derivation::deterministic_row_key(id).to_string()
}

#[test]
fn accept_clears_only_the_provisional_bit_and_writes_one_mutate_row_with_reason_accepted() {
    let store = InMemoryDrawerStore::new(0, None).unwrap();
    stored(&store, &fact("f-provisional", OTHER_BITS | KGFact::PROVISIONAL_MASK));
    store.accept_kg_fact("f-provisional", "reviewer", NOW).unwrap();
    let stored = store.get_kg_fact("f-provisional").unwrap().unwrap();
    assert!(!stored.is_provisional());
    assert_eq!(stored.operational_bitmap, OTHER_BITS);
    let events = store.audit_events_for_row(&row("f-provisional")).unwrap();
    assert_eq!(events.len(), 1);
    let event = &events[0];
    assert_eq!((event.verb.as_str(), event.reason.as_deref(), event.actor.as_str()), ("mutate", Some("accepted"), "reviewer"));
    // The audit entry carries only the fact review bits: bit 14 and every other
    // non-review bit are masked out.
    assert_eq!(event.after_bitmaps.1, 0);
    assert_eq!(event.before_bitmaps.map(|b| b.1), Some(KGFact::PROVISIONAL_MASK));
}

#[test]
fn the_accept_audit_entry_records_only_the_fact_review_bits_never_bit_14() {
    let store = InMemoryDrawerStore::new(0, None).unwrap();
    stored(&store, &fact("f-indexed", OTHER_BITS | KGFact::PROVISIONAL_MASK));
    assert!(store.get_kg_fact("f-indexed").unwrap().unwrap().is_fact_vectors_indexed());
    store.accept_kg_fact("f-indexed", "reviewer", NOW).unwrap();
    let events = store.audit_events_for_row(&row("f-indexed")).unwrap();
    let event = events.last().unwrap();
    let before = event.before_bitmaps.unwrap().1;
    let after = event.after_bitmaps.1;
    assert_eq!((before & !KGFact::REVIEW_BITS_MASK, after & !KGFact::REVIEW_BITS_MASK), (0, 0), "a non-review bit reached the audit entry");
    assert_eq!((before & KGFact::FACT_VECTORS_INDEXED_FLAG, after & KGFact::FACT_VECTORS_INDEXED_FLAG), (0, 0));
    assert_eq!((before, after), (KGFact::REVIEW_BITS_MASK, 0));
    // The stored row keeps bit 14 and every other bit; only bit 15 is cleared.
    assert_eq!(store.get_kg_fact("f-indexed").unwrap().unwrap().operational_bitmap, OTHER_BITS);
}

#[test]
fn accept_refuses_a_fact_that_is_not_provisional_and_leaves_it_unchanged() {
    let store = InMemoryDrawerStore::new(0, None).unwrap();
    stored(&store, &fact("f-manual", OTHER_BITS));
    assert_eq!(store.accept_kg_fact("f-manual", "reviewer", NOW).unwrap_err(),
        LocusKitError::InvalidContent("kgFact is not provisional: f-manual".into()));
    assert_eq!(store.get_kg_fact("f-manual").unwrap().unwrap().operational_bitmap, OTHER_BITS);
    assert!(store.audit_events_for_row(&row("f-manual")).unwrap().is_empty());
}

/// A provisional fact seeded in `state` with `trust` in the adjective bitmap
/// (state at bits 0-5, trust at bits 18-23), so the accept gate reads a declared
/// state. Accepted needs trust raws 3 to 5 (S-1); pending and contested take the
/// capture default, Verbatim.
fn fact_in_state(id: &str, state: State, trust: Trust) -> KGFact {
    let mut fact = fact(id, OTHER_BITS | KGFact::PROVISIONAL_MASK);
    fact.adjective_bitmap = state.raw_value() | (trust.raw_value() << 18);
    fact
}

/// Accepting a provisional fact in `state` clears bit 15 and nothing else: the
/// other operational bits and the adjective bitmap are unchanged, and one
/// `mutate` audit row with reason "accepted" is written.
fn assert_accept_clears_only_bit_15(state: State, trust: Trust, id: &str) {
    let store = InMemoryDrawerStore::new(0, None).unwrap();
    stored(&store, &fact_in_state(id, state, trust));
    let before = store.get_kg_fact(id).unwrap().unwrap();
    assert_eq!(before.state(), state, "seeded state");
    assert!(before.is_provisional(), "seeded provisional");

    store.accept_kg_fact(id, "reviewer", NOW).unwrap();

    let after = store.get_kg_fact(id).unwrap().unwrap();
    assert!(!after.is_provisional(), "bit 15 cleared");
    assert_eq!(after.operational_bitmap, OTHER_BITS, "only bit 15 moved");
    assert_eq!(after.adjective_bitmap, before.adjective_bitmap, "adjective bitmap moved");
    let events = store.audit_events_for_row(&row(id)).unwrap();
    assert_eq!(events.len(), 1, "one audit row");
    let event = &events[0];
    assert_eq!((event.verb.as_str(), event.reason.as_deref(), event.actor.as_str()), ("mutate", Some("accepted"), "reviewer"));
}

/// An accept of a Pending provisional fact clears bit 15 only, and writes one
/// `mutate` audit row with reason "accepted".
#[test]
fn accept_on_pending_fact_clears_only_bit_15() {
    assert_accept_clears_only_bit_15(State::Pending, Trust::Verbatim, "f-pending");
}

/// An accept of a Contested provisional fact clears bit 15 only, and writes one
/// `mutate` audit row with reason "accepted".
#[test]
fn accept_on_contested_fact_clears_only_bit_15() {
    assert_accept_clears_only_bit_15(State::Contested, Trust::Verbatim, "f-contested");
}

/// An accept of an Accepted provisional fact (trust Canonical, raw 3, the S-1
/// trust) clears bit 15 only, and writes one `mutate` audit row with reason
/// "accepted".
#[test]
fn accept_on_accepted_fact_clears_only_bit_15() {
    assert_accept_clears_only_bit_15(State::Accepted, Trust::Canonical, "f-accepted");
}

/// An absent fact is refused with its not-found text. A withdrawn provisional
/// fact is refused by the gate (`mutate` is refused on withdrawn), and the
/// refusal writes nothing: the fact's bitmaps and its audit trail are unchanged.
#[test]
fn accept_refuses_an_absent_fact_and_a_withdrawn_one() {
    let store = InMemoryDrawerStore::new(0, None).unwrap();
    assert_eq!(store.accept_kg_fact("f-absent", "reviewer", NOW).unwrap_err(),
        LocusKitError::InvalidContent("kgFact not found: f-absent".into()));

    store.add_kg_fact(&fact("f-declined", KGFact::PROVISIONAL_MASK)).unwrap();
    store.withdraw_kg_fact("f-declined", "reviewer", Some("declined"), NOW).unwrap();
    let before = store.get_kg_fact("f-declined").unwrap().unwrap();
    assert!(before.is_provisional(), "withdrawal keeps bit 15");
    let audit_before = store.audit_events_for_row(&row("f-declined")).unwrap().len();

    match store.accept_kg_fact("f-declined", "reviewer", NOW).unwrap_err() {
        LocusKitError::InvalidContent(detail) => {
            assert!(detail.starts_with("kgFact accept rejected by gate: "), "{detail}");
        }
        other => panic!("the accept of a withdrawn fact went through: {other:?}"),
    }
    let after = store.get_kg_fact("f-declined").unwrap().unwrap();
    assert_eq!(after.operational_bitmap, before.operational_bitmap, "operational bitmap moved");
    assert_eq!(after.adjective_bitmap, before.adjective_bitmap, "adjective bitmap moved");
    assert_eq!(store.audit_events_for_row(&row("f-declined")).unwrap().len(), audit_before, "no audit row written");
}

#[test]
fn the_review_state_reads_the_provisional_bit() {
    let provisional = fact("p", KGFact::PROVISIONAL_MASK);
    let accepted = fact("a", OTHER_BITS);
    assert!(KGFactReviewState::Provisional.contains(&provisional));
    assert!(!KGFactReviewState::Accepted.contains(&provisional));
    assert!(KGFactReviewState::Accepted.contains(&accepted));
    assert!(!KGFactReviewState::Provisional.contains(&accepted));
    assert_eq!(KGFactReviewState::from_name("provisional"), Some(KGFactReviewState::Provisional));
    assert_eq!(KGFactReviewState::from_name("userConfirmed"), None);
    assert_eq!(KGFactReviewState::Accepted.as_str(), "accepted");
}
