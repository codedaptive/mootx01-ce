// codechi:test rit
//! Accepted facts that arrive laxer than their source, and those the upgrade
//! backfill finds, are contested.
//!
//! The demotion passes the table check (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope, Accepted facts)

use std::collections::BTreeMap;

use locus_kit::adjectives::{AdjectiveSensitivity, Trust};
use locus_kit::fact_source_regrade::INBOUND_ACTOR;
use locus_kit::frames::MutationKind;
use locus_kit::inbound_sync::InboundSyncStorage;
use persistence_kit::*;
use substrate_types::RowState;

use super::support::{
    ACCEPTED, ACCESS, ACTIVE, CONTESTED_RAW, MUTATE_NOW, add_accepted, bits, demotion_events, events, fixture,
    fixture_named, record, regrade_events, row,
};

#[test]
fn accepted_facts_that_arrive_before_their_drawer_are_contested_when_a_stricter_drawer_arrives() {
    let a = fixture();
    a.estate.mutate_at(&a.source.id, MutationKind::CorrectTrust(Trust::Canonical), None, MUTATE_NOW).unwrap();
    add_accepted(&a, ACCEPTED);
    let mut fact = record(&a.storage, "kg_facts", ACCEPTED);
    a.estate.mutate_at(&a.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Elevated), None, MUTATE_NOW).unwrap();
    let drawer = record(&a.storage, "drawers", &a.source.id);
    let b = fixture_named("b");
    let id = ACCEPTED.replace("0000f0", "0000e0");
    fact.insert("id".into(), TypedValue::Text(id.clone()));
    let seam = InboundSyncStorage::new(b.storage.clone(), crate::support::fixed_clock::fixed_clock());
    seam.row_store().insert_sync("kg_facts", fact).unwrap();
    assert_eq!(bits(&row(&b.storage, "kg_facts", &id), "adjectiveBitmap") & 63, RowState::Accepted as i64);
    seam.row_store().upsert_sync("drawers", drawer, &["id".into()]).unwrap();
    let stored = bits(&row(&b.storage, "kg_facts", &id), "adjectiveBitmap");
    assert_eq!(stored & 63, CONTESTED_RAW);
    assert_eq!(stored >> 6 & 63, AdjectiveSensitivity::Elevated.raw_value());
    assert_eq!(demotion_events(&b, &id).len(), 1);
    assert_eq!(regrade_events(&b, &id).len(), 1);
}

#[test]
fn an_accepted_fact_arriving_under_a_stricter_held_source_is_filed_contested_and_under_a_laxer_one_as_sent() {
    let f = fixture();
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectTrust(Trust::Canonical), None, MUTATE_NOW).unwrap();
    add_accepted(&f, ACCEPTED);
    let tightened = "00000000-0000-4000-8000-00000000f009";
    let relaxed = "00000000-0000-4000-8000-00000000f00a";
    let mut sent_tight = record(&f.storage, "kg_facts", ACCEPTED);
    sent_tight.insert("id".into(), TypedValue::Text(tightened.into()));
    let mut sent_lax = sent_tight.clone();
    sent_lax.insert("id".into(), TypedValue::Text(relaxed.into()));
    let sent_bits = bits(&sent_tight, "adjectiveBitmap");
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Elevated), None, MUTATE_NOW).unwrap();
    let in_block = "00000000-0000-4000-8000-00000000f00f";
    let mut sent_in_block = sent_tight.clone();
    sent_in_block.insert("id".into(), TypedValue::Text(in_block.into()));
    let seam = InboundSyncStorage::new(f.storage.clone(), crate::support::fixed_clock::fixed_clock());
    seam.row_store().insert_sync("kg_facts", sent_tight).unwrap();
    seam.transaction(IsolationLevel::Serializable, &mut |txn| {
        txn.row_store().insert_sync("kg_facts", sent_in_block.clone()).map(|_| ())
    }).unwrap();
    for (path, id) in [("insert_sync", tightened), ("transaction", in_block)] {
        let stored = bits(&row(&f.storage, "kg_facts", id), "adjectiveBitmap");
        assert_eq!(stored & 63, CONTESTED_RAW, "{path}");
        assert_eq!(stored >> 6 & 63, AdjectiveSensitivity::Elevated.raw_value(), "{path}");
        let demotion = demotion_events(&f, id);
        assert!(demotion.len() == 1 && demotion[0].actor == INBOUND_ACTOR, "{path}");
        assert_eq!(demotion[0].before_bitmaps.map(|b| b.0), Some(sent_bits), "{path}");
        assert!(regrade_events(&f, id).is_empty(), "{path}: arrival writes no re-grade event");
    }
    // The held source relaxes on trust only (raw 3 -> 1): the accepted fact
    // is filed as sent, never widened.
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Normal), None, MUTATE_NOW).unwrap();
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectTrust(Trust::Observed), None, MUTATE_NOW).unwrap();
    InboundSyncStorage::new(f.storage.clone(), crate::support::fixed_clock::fixed_clock()).row_store().upsert_sync("kg_facts", sent_lax, &["id".into()]).unwrap();
    assert_eq!(bits(&row(&f.storage, "kg_facts", relaxed), "adjectiveBitmap"), sent_bits);
    assert!(events(&f, relaxed).is_empty());
}

#[test]
fn the_upgrade_backfill_contests_each_accepted_fact_laxer_than_its_source_once() {
    use locus_kit::fact_source_regrade::{backfill_accepted, UPGRADE_ACTOR};
    let f = fixture();
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectTrust(Trust::Canonical), None, MUTATE_NOW).unwrap();
    let prior = add_accepted(&f, ACCEPTED);
    let current = "00000000-0000-4000-8000-00000000f00c";
    // Raise the source behind the re-grade's back, as an estate written before
    // the floor rule holds it; then file an accepted fact that matches it.
    let source_state = bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap") & 63;
    let tightened = (prior & !((63 << 6) | 63)) | (AdjectiveSensitivity::Elevated.raw_value() << 6) | source_state;
    f.storage.row_store().update("drawers", BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(tightened))]),
        &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(f.source.id.clone()))).unwrap();
    add_accepted(&f, current);
    let current_before = row(&f.storage, "kg_facts", current);
    let active_events = events(&f, ACTIVE).len();
    assert_eq!(backfill_accepted(f.storage.as_ref(), 1_800_000_000_000).unwrap(), 1);
    let stored = bits(&row(&f.storage, "kg_facts", ACCEPTED), "adjectiveBitmap");
    assert_eq!(stored & 63, CONTESTED_RAW);
    assert_eq!(stored & ACCESS, tightened & ACCESS);
    let demotion = demotion_events(&f, ACCEPTED);
    assert!(demotion.len() == 1 && demotion[0].actor == UPGRADE_ACTOR);
    assert_eq!(regrade_events(&f, ACCEPTED).len(), 1);
    assert_eq!(row(&f.storage, "kg_facts", current), current_before, "a matching accepted fact stays");
    assert_eq!(events(&f, ACTIVE).len(), active_events, "active facts are not this step's");
    let event_count = events(&f, ACCEPTED).len();
    assert_eq!(backfill_accepted(f.storage.as_ref(), 1_800_000_000_000).unwrap(), 0);
    assert_eq!(events(&f, ACCEPTED).len(), event_count, "the second run writes nothing");
}
