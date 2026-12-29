// codechi:test rit
//! Receivers agree on a floor's trust and after a relaxation, whichever lands first.
//!
//! The filed-access floor (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor and Upgrade)

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::frames::MutationKind;
use locus_kit::inbound_sync::InboundSyncStorage;
use locus_kit::kg_fact::KGFact;
use persistence_kit::*;

use super::support::{ACCESS, ACTIVE, MUTATE_NOW, bits, fixture, fixture_named, record, row};

#[test]
fn the_receivers_trust_agreement_accepts_a_floors_trust_only_when_that_floor_holds_one() {
    use locus_kit::fact_source_regrade::stored_access_agrees;
    let adjective = |sensitivity: i64, exportability: i64, trust: i64| (sensitivity << 6) | (exportability << 12) | (trust << 18);
    let artifact = adjective(16, 0, 3);
    // Filed here under a held trust of 4, the source since relaxed to 1: the
    // fact keeps its floor's trust, which is neither side's.
    let stored = adjective(16, 0, 4);
    assert!(!stored_access_agrees(stored, artifact, Some(adjective(16, 0, 1)), None));
    assert!(stored_access_agrees(stored, artifact, Some(adjective(16, 0, 1)), Some(adjective(16, 0, 4))));
    // A floor whose trust is unfloored (raw 0) never excuses a trust of 0.
    assert!(!stored_access_agrees(adjective(16, 0, 0), artifact, Some(adjective(16, 0, 1)), Some(adjective(16, 32, 0))));
    // The floor never excuses a laxer sensitivity or exportability.
    assert!(!stored_access_agrees(adjective(0, 0, 4), artifact, Some(adjective(0, 0, 1)), Some(adjective(0, 0, 4))));
    assert!(!stored_access_agrees(adjective(16, 32, 4), artifact, Some(adjective(16, 32, 1)), Some(adjective(16, 32, 4))));
}

#[test]
fn receivers_agree_after_a_relaxation_fact_or_drawer_first_and_the_stale_source_case_stays_stricter() {
    let a = fixture();
    a.estate.mutate_at(&a.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Elevated), None, MUTATE_NOW).unwrap();
    let fact = record(&a.storage, "kg_facts", ACTIVE);
    let tightened = record(&a.storage, "drawers", &a.source.id);
    a.estate.mutate_at(&a.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Normal), None, MUTATE_NOW).unwrap();
    let relaxed = record(&a.storage, "drawers", &a.source.id);
    let origin = bits(&row(&a.storage, "kg_facts", ACTIVE), "adjectiveBitmap");
    assert_eq!((origin >> 6) & 63, 0, "the filing device relaxes back to the filed access");
    let mut unfloored = fact.clone();
    unfloored.insert("operationalBitmap".into(), TypedValue::Bitmap(bits(&fact, "operationalBitmap") & !KGFact::ACCESS_FLOOR_MASK));
    // The row as an append-only insert sends it: the filing access, no floor bits.
    let mut insert_time = record(&a.storage, "kg_facts", ACTIVE);
    insert_time.insert("adjectiveBitmap".into(), TypedValue::Bitmap(origin));
    insert_time.insert("operationalBitmap".into(), TypedValue::Bitmap(bits(&insert_time, "operationalBitmap") & !KGFact::ACCESS_FLOOR_MASK));
    for (label, sent, drawer_first) in [("fact first", &fact, false), ("drawer first", &fact, true),
        ("no sender floor", &unfloored, false), ("insert-time row", &insert_time, false)] {
        let b = fixture_named("b");
        let seam = InboundSyncStorage::new(b.storage.clone(), crate::support::fixed_clock::fixed_clock());
        let mut sent = sent.clone();
        let id = "00000000-0000-4000-8000-00000000e0ab";
        sent.insert("id".into(), TypedValue::Text(id.into()));
        sent.insert("sourceDrawerID".into(), TypedValue::Text(a.source.id.clone()));
        if drawer_first { seam.row_store().upsert_sync("drawers", tightened.clone(), &["id".into()]).unwrap(); }
        seam.row_store().insert_sync("kg_facts", sent).unwrap();
        if !drawer_first { seam.row_store().upsert_sync("drawers", tightened.clone(), &["id".into()]).unwrap(); }
        assert_eq!((bits(&row(&b.storage, "kg_facts", id), "adjectiveBitmap") >> 6) & 63, 16, "{label}: elevated while the source is");
        seam.row_store().upsert_sync("drawers", relaxed.clone(), &["id".into()]).unwrap();
        assert_eq!(bits(&row(&b.storage, "kg_facts", id), "adjectiveBitmap") & ACCESS, origin & ACCESS,
            "{label}: the receiver agrees with the filing device");
    }
    // The fail-safe divergence (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE,
    // Convergence): the receiver holds the source as it was before the
    // tightening when the tightened fact arrives, so it floors the tightened
    // field and stays stricter after the relaxation.
    let c = fixture_named("c");
    let seam = InboundSyncStorage::new(c.storage.clone(), crate::support::fixed_clock::fixed_clock());
    let mut sent = unfloored.clone();
    let id = "00000000-0000-4000-8000-00000000e0ac";
    sent.insert("id".into(), TypedValue::Text(id.into()));
    sent.insert("sourceDrawerID".into(), TypedValue::Text(a.source.id.clone()));
    seam.row_store().upsert_sync("drawers", relaxed.clone(), &["id".into()]).unwrap();
    seam.row_store().insert_sync("kg_facts", sent).unwrap();
    seam.row_store().upsert_sync("drawers", tightened.clone(), &["id".into()]).unwrap();
    seam.row_store().upsert_sync("drawers", relaxed.clone(), &["id".into()]).unwrap();
    assert_eq!((bits(&row(&c.storage, "kg_facts", id), "adjectiveBitmap") >> 6) & 63, 16, "pinned: stricter than the filing device, never laxer");
}
