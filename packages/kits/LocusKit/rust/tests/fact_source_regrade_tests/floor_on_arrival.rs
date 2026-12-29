// codechi:test rit
//! An arrival's floor: kept, converged with the sender's, refused when bad, never lowered by an upsert.
//!
//! The filed-access floor (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor and Upgrade)

use locus_kit::adjectives::{AdjectiveExportability, Trust};
use locus_kit::fact_source_regrade::{recording_floor, LAXEST_ACCESS};
use locus_kit::frames::MutationKind;
use locus_kit::inbound_sync::InboundSyncStorage;
use locus_kit::kg_fact::KGFact;
use persistence_kit::*;

use super::support::{
    ACCEPTED, ACCESS, ACTIVE, MUTATE_NOW, REVIEW_BITS, SECRET, bits, deliver_source, file, fixture, record, row,
    with,
};

#[test]
fn a_fact_that_arrived_secret_under_a_held_normal_source_keeps_that_floor_and_a_peers_looser_floor_never_loosens_it() {
    let f = fixture();
    let source = bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap");
    let mut sent = record(&f.storage, "kg_facts", ACTIVE);
    sent.insert("id".into(), TypedValue::Text(SECRET.into()));
    sent.insert("adjectiveBitmap".into(), TypedValue::Bitmap(with(source & !63, Some(48), None, None)));
    // The peer claims no floor on any field; the arrival rule's fields stand.
    sent.insert("operationalBitmap".into(), TypedValue::Bitmap(recording_floor(0, LAXEST_ACCESS)));
    let seam = InboundSyncStorage::new(f.storage.clone(), crate::support::fixed_clock::fixed_clock());
    seam.row_store().insert_sync("kg_facts", sent).unwrap();
    let fact = row(&f.storage, "kg_facts", SECRET);
    assert_eq!((bits(&fact, "adjectiveBitmap") >> 6) & 63, 48, "filed secret");
    assert_eq!(KGFact::access_floor_of(bits(&fact, "operationalBitmap")), Some(with(0, Some(48), Some(0), Some(0))),
        "the floor is the field it arrived stricter than its held source");
    deliver_source(&f, with(source, None, Some(32), None));
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectTrust(Trust::Derived), None, MUTATE_NOW).unwrap();
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectTrust(Trust::from_raw((source >> 18) & 63)), None, MUTATE_NOW).unwrap();
    let fact = row(&f.storage, "kg_facts", SECRET);
    assert_eq!((bits(&fact, "adjectiveBitmap") >> 6) & 63, 48, "still secret");
    assert!(!locus_kit::fact_source_regrade::is_public(bits(&fact, "adjectiveBitmap")), "still private");
    // A held row's floor is never rewritten by a peer's upsert.
    let mut again = record(&f.storage, "kg_facts", SECRET);
    again.insert("operationalBitmap".into(), TypedValue::Bitmap(0));
    seam.row_store().upsert_sync("kg_facts", again, &["id".into()]).unwrap();
    assert_eq!(bits(&row(&f.storage, "kg_facts", SECRET), "operationalBitmap") & KGFact::ACCESS_FLOOR_MASK,
        bits(&fact, "operationalBitmap") & KGFact::ACCESS_FLOOR_MASK);
}

#[test]
fn an_arrivals_floor_is_the_stricter_of_the_senders_and_its_own_and_a_bad_sender_floor_is_refused() {
    let f = fixture();
    let source = bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap");
    let seam = InboundSyncStorage::new(f.storage.clone(), crate::support::fixed_clock::fixed_clock());
    // Sent at the held source's access, with the sender's floor on sensitivity
    // (elevated) and trust (raw 5): the sensitivity is taken and the row filed
    // at it; the trust is not (the arrival rule files the held trust,
    // `without_trust`).
    let mut sent = record(&f.storage, "kg_facts", ACTIVE);
    sent.insert("id".into(), TypedValue::Text(SECRET.into()));
    sent.insert("adjectiveBitmap".into(), TypedValue::Bitmap(source & !63));
    sent.insert("operationalBitmap".into(), TypedValue::Bitmap(recording_floor(0, with(0, Some(16), Some(32), Some(5)))));
    seam.row_store().insert_sync("kg_facts", sent).unwrap();
    let fact = row(&f.storage, "kg_facts", SECRET);
    assert_eq!(KGFact::access_floor_of(bits(&fact, "operationalBitmap")), Some(with(0, Some(16), Some(32), Some(0))));
    assert_eq!((bits(&fact, "adjectiveBitmap") >> 6) & 63, 16, "filed at its floor's sensitivity");
    assert_eq!((bits(&fact, "adjectiveBitmap") >> 18) & 63, (source >> 18) & 63, "the held trust, not the sender's");
    // A sent floor bitmap with bit 17 clear is no floor: its bits are cleared.
    let mut stray = record(&f.storage, "kg_facts", ACTIVE);
    stray.insert("id".into(), TypedValue::Text(ACCEPTED.into()));
    stray.insert("adjectiveBitmap".into(), TypedValue::Bitmap(source & !63));
    stray.insert("operationalBitmap".into(),
        TypedValue::Bitmap(recording_floor(REVIEW_BITS, with(0, Some(48), None, None)) & !KGFact::ACCESS_FLOOR_RECORDED_FLAG));
    seam.row_store().insert_sync("kg_facts", stray).unwrap();
    assert_eq!(KGFact::access_floor_of(bits(&row(&f.storage, "kg_facts", ACCEPTED), "operationalBitmap")), Some(LAXEST_ACCESS),
        "no floor field: filed at its held source's access");
    // Refusals: a floor sensitivity between the tiers, and secret with public.
    let refused = "00000000-0000-4000-8000-00000000f0aa";
    for floor_bits in [with(0, Some(20), None, None), with(0, Some(48), Some(32), None)] {
        let mut bad = record(&f.storage, "kg_facts", ACTIVE);
        bad.insert("id".into(), TypedValue::Text(refused.into()));
        bad.insert("operationalBitmap".into(),
            TypedValue::Bitmap(KGFact::ACCESS_FLOOR_RECORDED_FLAG | ((floor_bits & ACCESS) << KGFact::ACCESS_FLOOR_SHIFT)));
        assert!(matches!(seam.row_store().insert_sync("kg_facts", bad), Err(StorageError::ConstraintViolation { .. })));
        assert!(f.storage.row_store().query("kg_facts",
            Some(&StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text(refused.into()))), &[], Some(1), None)
            .unwrap().is_empty(), "nothing written");
    }
}

#[test]
fn a_fact_sent_secret_and_public_is_refused_at_the_seam_and_the_public_sources_next_correction_commits() {
    let f = fixture();
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectExportability(AdjectiveExportability::Public), None, MUTATE_NOW).unwrap();
    let source = bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap");
    let mut sent = record(&f.storage, "kg_facts", ACTIVE);
    sent.insert("id".into(), TypedValue::Text(SECRET.into()));
    sent.insert("adjectiveBitmap".into(), TypedValue::Bitmap(with(source & !63, Some(48), Some(32), None)));
    let outcome = InboundSyncStorage::new(f.storage.clone(), crate::support::fixed_clock::fixed_clock()).row_store().insert_sync("kg_facts", sent);
    assert!(matches!(outcome, Err(StorageError::ConstraintViolation { .. })), "refused as I-22");
    assert!(f.storage.row_store().query("kg_facts",
        Some(&StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text(SECRET.into()))), &[], Some(1), None)
        .unwrap().is_empty(), "nothing written");
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectTrust(Trust::Derived), None, MUTATE_NOW).unwrap();
    assert_eq!((bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap") >> 18) & 63, 4, "the correction commits");
}

#[test]
fn an_upsert_of_a_held_fact_row_never_lowers_it_below_its_floor_recorded_or_not() {
    let f = fixture();
    let source = bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap");
    // Filed here secret and never re-graded: no floor recorded yet.
    file(&f, SECRET, with(source & !63, Some(48), None, None), 0);
    let mut lowered = record(&f.storage, "kg_facts", SECRET);
    lowered.insert("adjectiveBitmap".into(), TypedValue::Bitmap(source & !63));
    InboundSyncStorage::new(f.storage.clone(), crate::support::fixed_clock::fixed_clock()).row_store().upsert_sync("kg_facts", lowered, &["id".into()]).unwrap();
    let secret = row(&f.storage, "kg_facts", SECRET);
    assert_eq!((bits(&secret, "adjectiveBitmap") >> 6) & 63, 48, "still secret");
    assert_eq!(KGFact::access_floor_of(bits(&secret, "operationalBitmap")), Some(with(0, Some(48), Some(0), Some(0))),
        "the floor recorded is the field it holds stricter than its held source");
    // A floorless fact filed normal: a peer's tightened upsert, then its relaxed
    // one, leave it back at normal with the floor recorded.
    file(&f, ACCEPTED, source & !63, 0);
    let seam = InboundSyncStorage::new(f.storage.clone(), crate::support::fixed_clock::fixed_clock());
    for sensitivity in [16, 0] {
        let mut upsert = record(&f.storage, "kg_facts", ACCEPTED);
        upsert.insert("adjectiveBitmap".into(), TypedValue::Bitmap(with(source & !63, Some(sensitivity), None, None)));
        seam.row_store().upsert_sync("kg_facts", upsert, &["id".into()]).unwrap();
    }
    let back = row(&f.storage, "kg_facts", ACCEPTED);
    assert_eq!((bits(&back, "adjectiveBitmap") >> 6) & 63, 0, "back at its filed access");
    assert_eq!(KGFact::access_floor_of(bits(&back, "operationalBitmap")), Some(LAXEST_ACCESS),
        "the floor recorded before the access moved: filed at its source's access, no field floored");
}
