// codechi:test rit
//! An exportability change alone, local or from a peer, re-grades the facts, and a
//! public source makes its locally filed facts public.

use std::collections::BTreeMap;

use locus_kit::adjectives::{AdjectiveExportability, Trust};
use locus_kit::fact_source_regrade::INBOUND_ACTOR;
use locus_kit::frames::MutationKind;
use locus_kit::inbound_sync::InboundSyncStorage;
use locus_kit::kg_fact::KGFact;
use persistence_kit::*;
use substrate_types::RowState;

use super::support::{
    ACCESS, MUTATE_NOW, NOW, OPEN, REGRADED, UNTOUCHED, bits, events, file, fixture, record, regrade_events,
    row,
};

#[test]
fn an_exportability_correction_alone_regrades_the_facts_and_making_the_source_public_makes_its_locally_filed_facts_public() {
    let f = fixture();
    // An accepted fact needs a canonical source (S-1).
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectTrust(Trust::Canonical), None, MUTATE_NOW).unwrap();
    let canonical = row(&f.storage, "drawers", &f.source.id);
    let accepted = "00000000-0000-4000-8000-00000000f00b";
    let mut fact = KGFact::new(accepted.into(), "s".into(), "p".into(), "o".into(), f.source.id.clone(), NOW);
    fact.adjective_bitmap = (bits(&canonical, "adjectiveBitmap") & !63) | RowState::Accepted as i64;
    f.estate.add_kg_fact(&fact).expect("add accepted fact");
    let ids: Vec<&str> = REGRADED.iter().chain(UNTOUCHED.iter()).copied().chain([accepted]).collect();
    let before: BTreeMap<&str, _> = ids.iter().map(|id| (*id, (row(&f.storage, "kg_facts", id), regrade_events(&f, id).len()))).collect();

    // Making the source public relaxes it: every fact here was filed under the
    // source's own access, so no field is floored and each follows it public
    // with one event (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor); the accepted
    // fact stays as it is (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope, Accepted
    // facts), and retired facts are not re-graded.
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectExportability(AdjectiveExportability::Public), None, MUTATE_NOW).unwrap();
    let source = row(&f.storage, "drawers", &f.source.id);
    assert!(locus_kit::fact_source_regrade::is_public(bits(&source, "adjectiveBitmap")), "the source is public");
    for id in REGRADED {
        assert_eq!(bits(&row(&f.storage, "kg_facts", id), "adjectiveBitmap") & ACCESS, bits(&source, "adjectiveBitmap") & ACCESS,
            "{id}: public, as its source");
        assert_eq!(regrade_events(&f, id).len(), before[id].1 + 1, "{id}: one event");
    }
    for id in UNTOUCHED.iter().copied().chain([accepted]) {
        assert_eq!(row(&f.storage, "kg_facts", id), before[id].0, "{id}: unchanged");
        assert_eq!(regrade_events(&f, id).len(), before[id].1, "{id}: no event");
    }

    // A fact filed while the source is public, then the source made private
    // again: the exportability-only tightening reaches it with one event.
    file(&f, OPEN, bits(&source, "adjectiveBitmap") & !63, 0);
    let open_before = row(&f.storage, "kg_facts", OPEN);
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectExportability(AdjectiveExportability::Private), None, MUTATE_NOW).unwrap();
    let private_source = row(&f.storage, "drawers", &f.source.id);
    let open = row(&f.storage, "kg_facts", OPEN);
    assert_eq!(bits(&open, "adjectiveBitmap") & ACCESS, bits(&private_source, "adjectiveBitmap") & ACCESS, "the access fields follow the source");
    assert_eq!(bits(&open, "adjectiveBitmap") & !ACCESS, bits(&open_before, "adjectiveBitmap") & !ACCESS, "every other bit kept");
    assert_eq!(bits(&open, "operationalBitmap") & !KGFact::ACCESS_FLOOR_MASK, bits(&open_before, "operationalBitmap"), "operational bits kept");
    let regrade = regrade_events(&f, OPEN);
    assert_eq!(regrade.len(), 1, "one audit event");
    assert_eq!(regrade[0].before_bitmaps.map(|b| b.0), Some(bits(&open_before, "adjectiveBitmap")));
    assert_eq!(regrade[0].after_bitmaps.0, bits(&open, "adjectiveBitmap"));
    for id in REGRADED {
        assert_eq!(bits(&row(&f.storage, "kg_facts", id), "adjectiveBitmap"), bits(&before[id].0, "adjectiveBitmap"),
            "{id}: private again, as its source");
    }
    for id in UNTOUCHED.iter().copied().chain([accepted]) {
        assert_eq!(row(&f.storage, "kg_facts", id), before[id].0, "{id}: still unchanged");
    }

    // The same correction again writes nothing: no drawer row or event, no fact row or event.
    let drawer_events = events(&f, &f.source.id).len();
    let fact_events = events(&f, OPEN).len();
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectExportability(AdjectiveExportability::Private), None, MUTATE_NOW).unwrap();
    assert_eq!(events(&f, &f.source.id).len(), drawer_events, "no drawer event");
    assert_eq!(row(&f.storage, "drawers", &f.source.id), private_source, "no drawer write");
    assert_eq!(events(&f, OPEN).len(), fact_events, "no fact event");
    assert_eq!(row(&f.storage, "kg_facts", OPEN), open, "no fact write");
}

#[test]
fn a_peers_exportability_only_change_regrades_this_devices_facts_on_both_write_paths_and_public_reaches_its_locally_filed_facts() {
    for path in ["upsert_sync", "transaction"] {
        let f = fixture();
        let seam = InboundSyncStorage::new(f.storage.clone(), crate::support::fixed_clock::fixed_clock());
        let deliver = |exportability: i64| {
            let mut sent = record(&f.storage, "drawers", &f.source.id);
            // Exportability is bits 12-17; public is raw 32 (cookbook §2.3).
            let adjective = (bits(&sent, "adjectiveBitmap") & !(63 << 12)) | (exportability << 12);
            sent.insert("adjectiveBitmap".into(), TypedValue::Bitmap(adjective));
            if path == "upsert_sync" {
                seam.row_store().upsert_sync("drawers", sent.clone(), &["id".into()]).unwrap();
            } else {
                seam.transaction(IsolationLevel::Serializable, &mut |txn| {
                    txn.row_store().upsert_sync("drawers", sent.clone(), &["id".into()]).map(|_| ())
                }).unwrap();
            }
        };
        let before: BTreeMap<&str, _> = REGRADED.iter().chain(UNTOUCHED.iter()).map(|id| (*id, row(&f.storage, "kg_facts", id))).collect();
        deliver(32);
        for id in REGRADED {
            assert!(locus_kit::fact_source_regrade::is_public(bits(&row(&f.storage, "kg_facts", id), "adjectiveBitmap")),
                "{path} {id}: filed under the source's own access, public as its source");
            assert_eq!(regrade_events(&f, id).len(), 1, "{path} {id}: one event");
        }
        for id in UNTOUCHED {
            assert_eq!(row(&f.storage, "kg_facts", id), before[id], "{path} {id}: untouched");
            assert!(regrade_events(&f, id).is_empty(), "{path} {id}: no event");
        }
        file(&f, OPEN, bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap") & !63, 0);
        deliver(0);
        assert!(!locus_kit::fact_source_regrade::is_public(bits(&row(&f.storage, "kg_facts", OPEN), "adjectiveBitmap")),
            "{path}: private as the source");
        let regrade = regrade_events(&f, OPEN);
        assert!(regrade.len() == 1 && regrade[0].actor == INBOUND_ACTOR, "{path}");
        for id in UNTOUCHED { assert!(regrade_events(&f, id).is_empty(), "{path} {id}: untouched"); }
    }
}
