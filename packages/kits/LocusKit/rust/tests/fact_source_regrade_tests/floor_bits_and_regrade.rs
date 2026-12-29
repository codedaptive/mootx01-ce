// codechi:test zit
//! The floor's bit layout, and a re-grade following the source down only to the floor.
//!
//! The filed-access floor (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor and Upgrade)

use locus_kit::adjectives::{AdjectiveSensitivity, Trust};
use locus_kit::fact_source_regrade::{floor, recording_floor, stricter_fields, LAXEST_ACCESS};
use locus_kit::frames::MutationKind;
use locus_kit::kg_fact::KGFact;

use super::support::{
    ACCESS, ACTIVE, MUTATE_NOW, NOW, REVIEW_BITS, SECRET, bits, file, fixture, regrade_events, regrade_source,
    row, with,
};

#[test]
fn the_floor_bits_are_bit_17_recorded_bits_18_to_35_the_per_field_floor_and_bit_36_its_mark() {
    assert_eq!(KGFact::ACCESS_FLOOR_RECORDED_FLAG, 1 << 17);
    assert_eq!(KGFact::ACCESS_FLOOR_MASK, (1i64 << 37) - (1 << 17), "bits 17-36");
    assert_eq!(KGFact::ACCESS_FLOOR_PER_FIELD_FLAG, 1 << 36);
    assert_eq!(KGFact::ACCESS_FLOOR_MASK & KGFact::EXTRACTION_AXES_MASK, 0);
    assert_eq!(KGFact::ACCESS_FLOOR_MASK & (KGFact::FACT_VECTORS_INDEXED_FLAG | KGFact::PROVISIONAL_MASK | (1 << 13)), 0);
    let plain = KGFact::new("x".into(), "s".into(), "p".into(), "o".into(), "d".into(), NOW);
    assert_eq!(plain.access_floor(), None, "no floor recorded by default");
    let access = with(0, Some(48), Some(0), Some(4));
    let recorded = recording_floor(KGFact::PROVISIONAL_MASK, access | 2);
    assert_eq!(recorded & !KGFact::ACCESS_FLOOR_MASK, KGFact::PROVISIONAL_MASK, "every other bit kept");
    assert_ne!(recorded & KGFact::ACCESS_FLOOR_PER_FIELD_FLAG, 0, "every floor this build records is marked per field");
    let mut fact = plain.clone();
    fact.operational_bitmap = recorded;
    assert_eq!(fact.access_floor(), Some(access), "the access fields only, in adjective layout");
    assert_eq!(floor(recorded, 0, Some(0)), access, "a recorded floor is read as it is");
    assert_eq!(recorded & i64::MIN, 0, "never the sign bit");
    // The laxest value of each field: sensitivity normal, exportability public
    // (raw 32, not 0), trust raw 0.
    assert_eq!(LAXEST_ACCESS, with(0, Some(0), Some(32), Some(0)));
    // An unrecorded floor: the fields the fact holds stricter than its source.
    let source = with(0, Some(16), Some(32), Some(4));
    assert_eq!(floor(0, access | (1 << 40) | 2, Some(source)), with(0, Some(48), Some(0), Some(0)),
        "secret over elevated and private over public are floored; an equal trust is not");
    assert_eq!(floor(0, source, Some(source)), LAXEST_ACCESS, "a fact filed under its source's own access has no floor");
    assert_eq!(floor(0, with(0, None, None, Some(5)), Some(with(0, None, Some(32), Some(3)))), with(0, Some(0), Some(0), Some(5)),
        "a less trusted fact floors its trust");
    assert_eq!(floor(0, access | 2, None), access, "with no source to compare against, every field is floored");
    // A floor never holds secret and public (I-22): it is recorded private.
    let forbidden = with(0, Some(48), Some(32), Some(0));
    assert_eq!(floor(0, forbidden, None), with(0, Some(48), Some(0), Some(0)));
    assert_eq!(floor(0, with(0, Some(48), None, None), Some(with(0, None, Some(32), None))), with(0, Some(48), Some(0), Some(0)),
        "a floored secret floors exportability private");
    assert_eq!(KGFact::access_floor_of(recording_floor(0, forbidden)), Some(with(0, Some(48), Some(0), Some(0))));
    assert_eq!(stricter_fields(source, source), LAXEST_ACCESS);
}

#[test]
fn a_fact_filed_here_under_a_private_source_follows_it_public_and_its_trust_both_ways_locally_and_from_a_peer() {
    for path in ["local", "peer"] {
        let f = fixture();
        let source = bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap");
        assert!(!locus_kit::fact_source_regrade::is_public(source), "capture files the source private");
        let filed = bits(&row(&f.storage, "kg_facts", ACTIVE), "adjectiveBitmap");
        // Made public: the fact is public.
        regrade_source(&f, path, with(source, None, Some(32), None));
        assert!(locus_kit::fact_source_regrade::is_public(bits(&row(&f.storage, "kg_facts", ACTIVE), "adjectiveBitmap")),
            "{path}: public, as its source");
        // Trust lowered to derived (raw 4), then raised to canonical (raw 3) and
        // to observed (raw 1): the fact's trust follows each step.
        for trust in [Trust::Derived, Trust::Canonical, Trust::Observed] {
            regrade_source(&f, path, with(source, None, Some(32), Some(trust.raw_value())));
            assert_eq!((bits(&row(&f.storage, "kg_facts", ACTIVE), "adjectiveBitmap") >> 18) & 63, trust.raw_value(),
                "{path}: the source's trust {trust:?}");
        }
        // Back to private and the filed trust: the fact is back where it was filed.
        regrade_source(&f, path, source);
        let fact = row(&f.storage, "kg_facts", ACTIVE);
        assert_eq!(bits(&fact, "adjectiveBitmap"), filed, "{path}: back to its filed access");
        assert_eq!(KGFact::access_floor_of(bits(&fact, "operationalBitmap")), Some(LAXEST_ACCESS), "{path}: no field floored");
    }
}

#[test]
fn a_fact_filed_secret_under_a_normal_source_stays_secret_through_every_regrade_locally_and_from_a_peer() {
    for path in ["local", "peer"] {
        let f = fixture();
        let source = bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap");
        assert_eq!((source >> 6) & 63, 0, "the source is normal");
        let filed = with(source & !63, Some(48), None, None);
        file(&f, SECRET, filed, 0);
        // A sensitivity re-grade, a trust re-grade and an exportability-only re-grade.
        let steps = [with(source, Some(16), None, None), with(source, Some(16), None, Some(4)),
                     with(source, Some(16), Some(32), Some(4))];
        for step in steps {
            regrade_source(&f, path, step);
            let fact = bits(&row(&f.storage, "kg_facts", SECRET), "adjectiveBitmap");
            assert_eq!((fact >> 6) & 63, 48, "{path}: still secret");
            assert!(!locus_kit::fact_source_regrade::is_public(fact), "{path}: never public (a floored secret floors exportability, I-22)");
            assert_eq!((fact >> 18) & 63, (step >> 18) & 63, "{path}: its trust, filed as the source's, follows the source");
            // A fact filed under the source's own access follows it on every field.
            let active = bits(&row(&f.storage, "kg_facts", ACTIVE), "adjectiveBitmap");
            assert_eq!(active & ACCESS, step & ACCESS, "{path}: the source's access");
        }
        // Back to where it started: the secret fact keeps its filed access.
        regrade_source(&f, path, source);
        let fact = row(&f.storage, "kg_facts", SECRET);
        assert_eq!(bits(&fact, "adjectiveBitmap"), filed, "{path}: back to its filed access, never below it");
        assert_ne!(bits(&fact, "operationalBitmap") & KGFact::ACCESS_FLOOR_RECORDED_FLAG, 0, "{path}: floor recorded");
        assert_eq!(KGFact::access_floor_of(bits(&fact, "operationalBitmap")), Some(with(0, Some(48), Some(0), Some(0))),
            "{path}: the recorded floor holds only the fields filed stricter than the source");
    }
}

#[test]
fn tightening_above_the_floor_tightens_the_fact_and_relaxing_back_lowers_it_only_to_its_floor() {
    let f = fixture();
    let source = bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap");
    let filed = with(source & !63, Some(16), None, None);
    file(&f, SECRET, filed, REVIEW_BITS);
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Secret), None, MUTATE_NOW).unwrap();
    let fact = row(&f.storage, "kg_facts", SECRET);
    assert_eq!((bits(&fact, "adjectiveBitmap") >> 6) & 63, 48, "tightened to secret");
    assert_eq!(bits(&fact, "operationalBitmap") & !KGFact::ACCESS_FLOOR_MASK, REVIEW_BITS, "other operational bits kept");
    let first = regrade_events(&f, SECRET).remove(0);
    assert_eq!(first.before_bitmaps.map(|b| b.1), Some(REVIEW_BITS));
    assert_eq!(first.after_bitmaps.1, bits(&fact, "operationalBitmap"), "the event records the floor it wrote");
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Normal), None, MUTATE_NOW).unwrap();
    assert_eq!(bits(&row(&f.storage, "kg_facts", SECRET), "adjectiveBitmap"), filed, "lowered only to its floor (elevated)");
    // A fact filed under the source's own access goes all the way back.
    assert_eq!(bits(&row(&f.storage, "kg_facts", ACTIVE), "adjectiveBitmap") & ACCESS, source & ACCESS);
}
