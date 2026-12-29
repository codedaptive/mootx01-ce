// codechi:test rit
//! A live re-grade marks a stored whole floor per field.
//!
//! The filed-access floor (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor and Upgrade)

use std::collections::BTreeMap;

use locus_kit::adjectives::{AdjectiveSensitivity, Trust};
use locus_kit::fact_source_regrade::recording_floor;
use locus_kit::frames::MutationKind;
use locus_kit::inbound_sync::InboundSyncStorage;
use locus_kit::kg_fact::KGFact;
use persistence_kit::*;

use super::support::{
    ACCEPTED, ACCESS, CONTESTED_RAW, MUTATE_NOW, SECRET, add_accepted, bits, file, fixture, record,
    regrade_source, row, with,
};

#[test]
fn a_live_regrade_marks_a_stored_whole_floor() {
    use locus_kit::fact_source_regrade::{backfill_lax, is_public};
    let f = fixture();
    let source = bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap");
    // Filed elevated under a normal source, with the whole floor recorded (every
    // field, bit 36 clear).
    let filed = with(source & !63, Some(16), None, None);
    file(&f, SECRET, filed, 0);
    f.storage.row_store().update("kg_facts",
        BTreeMap::from([("operationalBitmap".to_string(),
            TypedValue::Bitmap(recording_floor(0, filed) & !KGFact::ACCESS_FLOOR_PER_FIELD_FLAG))]),
        &StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text(SECRET.into()))).unwrap();
    let planted = bits(&row(&f.storage, "kg_facts", SECRET), "operationalBitmap");
    // A live re-grade that writes the fact: the trust tightened to ambient. The
    // write records the stored whole floor as it records any floor: marked
    // (S-289).
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectTrust(Trust::Ambient), None, MUTATE_NOW).unwrap();
    let regraded = row(&f.storage, "kg_facts", SECRET);
    assert_eq!((bits(&regraded, "adjectiveBitmap") >> 18) & 63, 6, "the re-grade wrote the fact");
    assert_eq!(KGFact::access_floor_of(bits(&regraded, "operationalBitmap")), KGFact::access_floor_of(planted),
        "the floor payload is unchanged");
    assert_eq!(bits(&regraded, "operationalBitmap"), planted | KGFact::ACCESS_FLOOR_PER_FIELD_FLAG,
        "the stored whole floor is marked, every other operational bit kept");
    // The upgrade repair never re-derives a marked floor.
    let marked = record(&f.storage, "kg_facts", SECRET);
    backfill_lax(f.storage.as_ref(), 1_800_000_000_000).unwrap();
    assert_eq!(record(&f.storage, "kg_facts", SECRET), marked, "the repair leaves the marked floor");
    // Made public, and the trust back: the whole floor holds every field.
    regrade_source(&f, "local", with(source, None, Some(32), None));
    let fact = bits(&row(&f.storage, "kg_facts", SECRET), "adjectiveBitmap");
    assert!(!is_public(fact), "still private, its floored exportability");
    assert_eq!((fact >> 6) & 63, 16, "still elevated, its floored sensitivity");
}

#[test]
fn a_sync_demoted_accepted_whole_floor_is_marked_by_the_live_regrade() {
    use locus_kit::fact_source_regrade::{backfill_accepted, backfill_lax, is_public, sensitivity_rank};
    let f = fixture();
    // An accepted fact needs a canonical source (S-1); elevated, so the floor
    // holds a field stricter than the laxest.
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectTrust(Trust::Canonical), None, MUTATE_NOW).unwrap();
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Elevated), None, MUTATE_NOW).unwrap();
    let accepted = add_accepted(&f, ACCEPTED);
    // An old whole floor (bit 17 set, bit 36 clear) at the accepted access.
    let filed_operational = bits(&row(&f.storage, "kg_facts", ACCEPTED), "operationalBitmap");
    f.storage.row_store().update("kg_facts",
        BTreeMap::from([("operationalBitmap".to_string(),
            TypedValue::Bitmap(recording_floor(filed_operational, accepted) & !KGFact::ACCESS_FLOOR_PER_FIELD_FLAG))]),
        &StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text(ACCEPTED.into()))).unwrap();
    let planted = record(&f.storage, "kg_facts", ACCEPTED);
    let planted_floor = KGFact::access_floor_of(bits(&planted, "operationalBitmap"));
    assert_eq!(planted_floor, Some(accepted & ACCESS));
    // A successful upgrade passes it untouched: accepted, at its source's access.
    assert_eq!(backfill_accepted(f.storage.as_ref(), 1_800_000_000_000).unwrap(), 0);
    backfill_lax(f.storage.as_ref(), 1_800_000_000_000).unwrap();
    assert_eq!(record(&f.storage, "kg_facts", ACCEPTED), planted, "both repairs leave it");
    // A peer's demotion arrives: the held row, contested, same access.
    let mut sent = planted.clone();
    sent.insert("adjectiveBitmap".into(), TypedValue::Bitmap((accepted & !63) | CONTESTED_RAW));
    InboundSyncStorage::new(f.storage.clone(), crate::support::fixed_clock::fixed_clock()).row_store().upsert_sync("kg_facts", sent, &["id".into()]).unwrap();
    let contested = row(&f.storage, "kg_facts", ACCEPTED);
    let held_operational = bits(&contested, "operationalBitmap");
    assert_eq!(bits(&contested, "adjectiveBitmap") & 63, CONTESTED_RAW, "stored contested");
    assert_ne!(held_operational & KGFact::ACCESS_FLOOR_RECORDED_FLAG, 0, "the floor still recorded");
    assert_eq!(held_operational & KGFact::ACCESS_FLOOR_PER_FIELD_FLAG, 0, "still unmarked");
    assert_eq!(KGFact::access_floor_of(held_operational), planted_floor, "the floor payload unchanged");
    // A live re-grade that writes it: the trust tightened to ambient.
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectTrust(Trust::Ambient), None, MUTATE_NOW).unwrap();
    let written = row(&f.storage, "kg_facts", ACCEPTED);
    let adjective = bits(&written, "adjectiveBitmap");
    assert_ne!(adjective, bits(&contested, "adjectiveBitmap"), "the re-grade wrote the fact");
    let floor = planted_floor.unwrap();
    let at_least_as_strict_as_the_floor = |fact: i64, label: &str| {
        assert!(sensitivity_rank(fact) >= sensitivity_rank(floor), "{label}: sensitivity");
        assert!(is_public(floor) || !is_public(fact), "{label}: exportability");
        assert!((fact >> 18) & 63 >= (floor >> 18) & 63, "{label}: trust");
    };
    at_least_as_strict_as_the_floor(adjective, "after the re-grade");
    assert_eq!(KGFact::access_floor_of(bits(&written, "operationalBitmap")), planted_floor, "the floor payload unchanged");
    assert_eq!(bits(&written, "operationalBitmap"), held_operational | KGFact::ACCESS_FLOOR_PER_FIELD_FLAG,
        "the stored whole floor is marked, every other operational bit kept");
    // Relaxed back to a normal, canonical source: every floored field holds.
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Normal), None, MUTATE_NOW).unwrap();
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectTrust(Trust::Canonical), None, MUTATE_NOW).unwrap();
    let relaxed = bits(&row(&f.storage, "kg_facts", ACCEPTED), "adjectiveBitmap");
    at_least_as_strict_as_the_floor(relaxed, "after the relaxation");
    assert_eq!((relaxed >> 6) & 63, 16, "still elevated, its floored sensitivity");
}
