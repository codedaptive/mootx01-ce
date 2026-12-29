// codechi:test rit
//! Facts that arrive under a held source, or before their drawer, take the source's access.
//!
//! The demotion passes the table check (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope, Accepted facts)

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::fact_source_regrade::{floor_recorded_reason, INBOUND_ACTOR};
use locus_kit::frames::MutationKind;
use locus_kit::inbound_sync::InboundSyncStorage;
use locus_kit::kg_fact::KGFact;
use persistence_kit::*;

use super::support::{
    ACCESS, ACTIVE, MUTATE_NOW, NOW, REGRADED, bits, events, fixture, fixture_named, record, regrade_events,
    row, with,
};

#[test]
fn a_fact_already_at_the_sources_access_keeps_its_access_and_filed_stricter_its_floor_alone_is_recorded() {
    let f = fixture();
    let ahead = "00000000-0000-4000-8000-00000000f007";
    let restricted = (f.source.adjective_bitmap & !(63 << 6)) | (AdjectiveSensitivity::Restricted.raw_value() << 6);
    let mut fact = KGFact::new(ahead.into(), "s".into(), "p".into(), "o".into(), f.source.id.clone(), NOW);
    fact.adjective_bitmap = (restricted & !63) | (1 << 40);
    f.estate.add_kg_fact(&fact).unwrap();
    let before = row(&f.storage, "kg_facts", ahead);
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Restricted), None, MUTATE_NOW).unwrap();
    let after = row(&f.storage, "kg_facts", ahead);
    assert_eq!(bits(&after, "adjectiveBitmap"), bits(&before, "adjectiveBitmap"), "access and bits 24-63 kept");
    // It was filed restricted under a normal source: the floor is recorded now,
    // read against the source before the write, so the relaxation that may
    // follow still stops at restricted.
    assert_eq!(KGFact::access_floor_of(bits(&after, "operationalBitmap")), Some(with(0, Some(32), Some(32), Some(0))));
    let regrade = regrade_events(&f, ahead);
    assert!(regrade.len() == 1 && regrade[0].reason.as_deref() == Some(floor_recorded_reason(&f.source.id).as_str()));
    assert_eq!(regrade_events(&f, ACTIVE).len(), 1);
}

#[test]
fn a_late_fact_arrives_under_the_held_sources_access_with_no_event() {
    let f = fixture();
    let late_id = "00000000-0000-4000-8000-00000000f008";
    let mut late = record(&f.storage, "kg_facts", ACTIVE);
    late.insert("id".into(), TypedValue::Text(late_id.into()));
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Elevated), None, MUTATE_NOW).unwrap();
    let source = row(&f.storage, "drawers", &f.source.id);
    InboundSyncStorage::new(f.storage.clone(), crate::support::fixed_clock::fixed_clock()).row_store().insert_sync("kg_facts", late.clone()).unwrap();
    let arrived = row(&f.storage, "kg_facts", late_id);
    assert_eq!(bits(&arrived, "adjectiveBitmap") & ACCESS, bits(&source, "adjectiveBitmap") & ACCESS);
    assert_eq!(bits(&arrived, "adjectiveBitmap") & !ACCESS, bits(&late, "adjectiveBitmap") & !ACCESS);
    assert!(events(&f, late_id).is_empty());
}

#[test]
fn facts_that_arrive_before_their_drawer_are_regraded_when_it_arrives_on_both_paths() {
    for path in ["upsert_sync", "transaction"] {
        let a = fixture();
        let facts: Vec<_> = REGRADED.iter().map(|id| record(&a.storage, "kg_facts", id)).collect();
        a.estate.mutate_at(&a.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Elevated), None, MUTATE_NOW).unwrap();
        let drawer = record(&a.storage, "drawers", &a.source.id);
        let elevated = bits(&drawer, "adjectiveBitmap");
        // Device B holds the estate's other rows but not this drawer yet.
        let b = fixture_named("b");
        let seam = InboundSyncStorage::new(b.storage.clone(), crate::support::fixed_clock::fixed_clock());
        for fact in &facts {
            let mut fact = fact.clone();
            // B's fixture already holds these ids; file them under fresh ids.
            let id = match fact.get("id") { Some(TypedValue::Text(id)) => id.replace("0000f0", "0000e0"), _ => unreachable!() };
            fact.insert("id".into(), TypedValue::Text(id));
            seam.row_store().insert_sync("kg_facts", fact).unwrap();
        }
        if path == "upsert_sync" {
            seam.row_store().upsert_sync("drawers", drawer.clone(), &["id".into()]).unwrap();
        } else {
            seam.transaction(IsolationLevel::Serializable, &mut |txn| {
                txn.row_store().upsert_sync("drawers", drawer.clone(), &["id".into()]).map(|_| ())
            }).unwrap();
        }
        for id in REGRADED {
            let id = id.replace("0000f0", "0000e0");
            assert_eq!(bits(&row(&b.storage, "kg_facts", &id), "adjectiveBitmap") & ACCESS, elevated & ACCESS, "{path} {id}");
            let regrade = regrade_events(&b, &id);
            assert!(regrade.len() == 1 && regrade[0].actor == INBOUND_ACTOR, "{path} {id}");
        }
    }
}
