// codechi:test rit
//! A held fact row and an arrival record the floor against the held source; filed
//! floor bits are stripped.
//!
//! The floor against the source at filing time (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Upgrade)

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::fact_source_regrade::recording_floor;
use locus_kit::frames::MutationKind;
use locus_kit::inbound_sync::InboundSyncStorage;
use locus_kit::kg_fact::KGFact;
use persistence_kit::*;

use super::support::{ACCESS, ACTIVE, MUTATE_NOW, REVIEW_BITS, SECRET, bits, file, fixture, fixture_named, record, row, with};

#[test]
fn an_upsert_of_a_held_fact_row_never_lowers_it_below_its_held_source() {
    let f = fixture();
    let seam = InboundSyncStorage::new(f.storage.clone(), crate::support::fixed_clock::fixed_clock());
    let held = bits(&row(&f.storage, "kg_facts", ACTIVE), "adjectiveBitmap");
    // At its source's access, no floor recorded: a re-delivery sends it public.
    let mut upsert = record(&f.storage, "kg_facts", ACTIVE);
    upsert.insert("adjectiveBitmap".into(), TypedValue::Bitmap(with(held, None, Some(32), None)));
    seam.row_store().upsert_sync("kg_facts", upsert, &["id".into()]).unwrap();
    assert_eq!(bits(&row(&f.storage, "kg_facts", ACTIVE), "adjectiveBitmap") & ACCESS, held & ACCESS,
        "still private: never laxer than its source");
    // The source tightened to secret here; a re-delivery sends the fact normal.
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Secret), None, MUTATE_NOW).unwrap();
    let mut lowered = record(&f.storage, "kg_facts", ACTIVE);
    lowered.insert("adjectiveBitmap".into(), TypedValue::Bitmap(with(held, Some(0), None, None)));
    seam.row_store().upsert_sync("kg_facts", lowered, &["id".into()]).unwrap();
    assert_eq!((bits(&row(&f.storage, "kg_facts", ACTIVE), "adjectiveBitmap") >> 6) & 63, 48, "still secret, as its source");
}

#[test]
fn an_arrival_records_the_same_floor_trust_included_whether_the_fact_or_its_drawer_lands_first() {
    let a = fixture();
    let drawer = record(&a.storage, "drawers", &a.source.id);
    let source = bits(&drawer, "adjectiveBitmap");
    let mut fact = record(&a.storage, "kg_facts", ACTIVE);
    // Sent less trusted than the source (raw 5 against the source's own).
    fact.insert("adjectiveBitmap".into(), TypedValue::Bitmap(with(source & !63, None, None, Some(5))));
    fact.insert("operationalBitmap".into(), TypedValue::Bitmap(0));
    let id = "00000000-0000-4000-8000-00000000e0ad";
    fact.insert("id".into(), TypedValue::Text(id.into()));
    let mut floors = Vec::new();
    let mut filed = Vec::new();
    for (label, drawer_first) in [("b", false), ("c", true)] {
        let b = fixture_named(label);
        let seam = InboundSyncStorage::new(b.storage.clone(), crate::support::fixed_clock::fixed_clock());
        if drawer_first { seam.row_store().upsert_sync("drawers", drawer.clone(), &["id".into()]).unwrap(); }
        seam.row_store().insert_sync("kg_facts", fact.clone()).unwrap();
        if !drawer_first { seam.row_store().upsert_sync("drawers", drawer.clone(), &["id".into()]).unwrap(); }
        let stored = row(&b.storage, "kg_facts", id);
        floors.push(KGFact::access_floor_of(bits(&stored, "operationalBitmap")));
        filed.push(bits(&stored, "adjectiveBitmap"));
    }
    assert_eq!(floors[0], floors[1], "the same floor in either order");
    assert_eq!(filed[0], filed[1], "filed the same in either order");
    assert_eq!(floors[0].map(|f| (f >> 18) & 63), Some(0), "trust is not floored");
    assert_eq!((filed[0] >> 18) & 63, (source >> 18) & 63, "the held trust");
}

#[test]
fn a_fact_filed_with_floor_bits_is_stored_without_them() {
    let f = fixture();
    let source = bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap");
    let planted = recording_floor(REVIEW_BITS, with(0, Some(0), None, None));
    file(&f, SECRET, with(source & !63, Some(48), None, None), planted);
    assert_eq!(bits(&row(&f.storage, "kg_facts", SECRET), "operationalBitmap"), REVIEW_BITS, "bits 17-36 masked, every other bit kept");
}
