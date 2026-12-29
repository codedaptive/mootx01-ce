// codechi:test rit
//! A peer's tightening contests accepted copies; its relaxation leaves them untouched.
//!
//! The demotion passes the table check (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope, Accepted facts)

use std::collections::BTreeMap;

use locus_kit::adjectives::{AdjectiveExportability, AdjectiveSensitivity, Trust};
use locus_kit::fact_source_regrade::INBOUND_ACTOR;
use locus_kit::frames::MutationKind;
use locus_kit::inbound_sync::InboundSyncStorage;
use persistence_kit::*;

use super::support::{
    ACCEPTED, CONTESTED_RAW, MUTATE_NOW, add_accepted, bits, demotion_events, events, fixture, record,
    regrade_events, row,
};

#[test]
fn a_peers_tightening_contests_accepted_copies_on_both_paths_and_a_mixed_change_takes_the_stricter_of_each_field() {
    for path in ["upsert_sync", "transaction"] {
        let f = fixture();
        f.estate.mutate_at(&f.source.id, MutationKind::CorrectTrust(Trust::Canonical), None, MUTATE_NOW).unwrap();
        let prior = add_accepted(&f, ACCEPTED);
        // The peer's row: sensitivity up (tightens), trust raw 3 -> 1 (relaxes).
        let mut drawer = record(&f.storage, "drawers", &f.source.id);
        let mut adjective = bits(&drawer, "adjectiveBitmap");
        adjective = (adjective & !(63 << 6)) | (AdjectiveSensitivity::Elevated.raw_value() << 6);
        adjective = (adjective & !(63 << 18)) | (Trust::Observed.raw_value() << 18);
        drawer.insert("adjectiveBitmap".into(), TypedValue::Bitmap(adjective));
        let seam = InboundSyncStorage::new(f.storage.clone(), crate::support::fixed_clock::fixed_clock());
        if path == "upsert_sync" {
            seam.row_store().upsert_sync("drawers", drawer.clone(), &["id".into()]).unwrap();
        } else {
            seam.transaction(IsolationLevel::Serializable, &mut |txn| {
                txn.row_store().upsert_sync("drawers", drawer.clone(), &["id".into()]).map(|_| ())
            }).unwrap();
        }
        let fact = bits(&row(&f.storage, "kg_facts", ACCEPTED), "adjectiveBitmap");
        // Sensitivity takes the source's elevated; trust keeps the fact's
        // canonical (raw 3), never the relaxed observed (raw 1).
        assert_eq!(fact, (prior & !((63 << 6) | 63)) | (AdjectiveSensitivity::Elevated.raw_value() << 6) | CONTESTED_RAW,
            "{path}: contested, the stricter of each field");
        let demotion = demotion_events(&f, ACCEPTED);
        let regrade = regrade_events(&f, ACCEPTED);
        assert!(demotion.len() == 1 && demotion[0].actor == INBOUND_ACTOR, "{path}");
        assert!(regrade.len() == 1 && regrade[0].actor == INBOUND_ACTOR, "{path}");
    }
}

#[test]
fn a_relaxation_withheld_from_an_accepted_fact_is_never_delivered_by_a_later_tightening() {
    use locus_kit::fact_source_regrade::{backfill_accepted, is_public};
    for path in ["local", "peer", "backfill"] {
        let f = fixture();
        f.estate.mutate_at(&f.source.id, MutationKind::CorrectTrust(Trust::Canonical), None, MUTATE_NOW).unwrap();
        let prior = add_accepted(&f, ACCEPTED);
        // The source is made public (a relaxation: the accepted fact stays private) ...
        f.estate.mutate_at(&f.source.id, MutationKind::CorrectExportability(AdjectiveExportability::Public), None, MUTATE_NOW).unwrap();
        assert!(!is_public(bits(&row(&f.storage, "kg_facts", ACCEPTED), "adjectiveBitmap")));
        // ... then its trust falls one step (raw 3 -> 4: a tightening).
        let derived = |adjective: i64| (adjective & !(63 << 18)) | (Trust::Derived.raw_value() << 18);
        match path {
            "local" => { f.estate.mutate_at(&f.source.id, MutationKind::CorrectTrust(Trust::Derived), None, MUTATE_NOW).unwrap(); }
            "peer" => {
                let mut drawer = record(&f.storage, "drawers", &f.source.id);
                let adjective = derived(bits(&drawer, "adjectiveBitmap"));
                drawer.insert("adjectiveBitmap".into(), TypedValue::Bitmap(adjective));
                InboundSyncStorage::new(f.storage.clone(), crate::support::fixed_clock::fixed_clock()).row_store().upsert_sync("drawers", drawer, &["id".into()]).unwrap();
            }
            _ => {
                // Behind the re-grade's back, as an estate written before the floor rule.
                let adjective = derived(bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap"));
                f.storage.row_store().update("drawers", BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(adjective))]),
                    &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(f.source.id.clone()))).unwrap();
                assert_eq!(backfill_accepted(f.storage.as_ref(), 1_800_000_000_000).unwrap(), 1);
            }
        }
        let fact = bits(&row(&f.storage, "kg_facts", ACCEPTED), "adjectiveBitmap");
        assert_eq!(fact & 63, CONTESTED_RAW, "{path}: contested");
        assert!(!is_public(fact), "{path}: never made public");
        assert_eq!(fact >> 18 & 63, Trust::Derived.raw_value(), "{path}: the stricter trust");
        assert_eq!(fact >> 6 & 63, prior >> 6 & 63, "{path}: sensitivity kept");
    }
}

#[test]
fn a_peers_relaxation_leaves_accepted_copies_untouched() {
    let f = fixture();
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectTrust(Trust::Canonical), None, MUTATE_NOW).unwrap();
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Elevated), None, MUTATE_NOW).unwrap();
    add_accepted(&f, ACCEPTED);
    let before = row(&f.storage, "kg_facts", ACCEPTED);
    let mut drawer = record(&f.storage, "drawers", &f.source.id);
    let relaxed = bits(&drawer, "adjectiveBitmap") & !(63 << 6);
    drawer.insert("adjectiveBitmap".into(), TypedValue::Bitmap(relaxed));
    InboundSyncStorage::new(f.storage.clone(), crate::support::fixed_clock::fixed_clock()).row_store().upsert_sync("drawers", drawer, &["id".into()]).unwrap();
    assert_eq!(row(&f.storage, "kg_facts", ACCEPTED), before);
    assert!(events(&f, ACCEPTED).is_empty());
}
