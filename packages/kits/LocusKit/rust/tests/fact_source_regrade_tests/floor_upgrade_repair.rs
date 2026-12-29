// codechi:test rit
//! The upgrade repair raises laxer facts and re-derives recorded floors, once.
//!
//! The filed-access floor (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor and Upgrade)

use std::collections::BTreeMap;

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::fact_source_regrade::{stricter, LAXEST_ACCESS};
use locus_kit::frames::MutationKind;
use locus_kit::inbound_sync::InboundSyncStorage;
use locus_kit::kg_fact::KGFact;
use persistence_kit::*;

use super::support::{
    ACCEPTED, ACTIVE, MUTATE_NOW, REGRADED, SECRET, UNTOUCHED, add_accepted, bits, events, file, fixture,
    record, regrade_events, row, with,
};

#[test]
fn the_upgrade_repair_moves_each_active_pending_and_contested_fact_to_the_stricter_of_its_floor_and_source_once() {
    use locus_kit::fact_source_regrade::{backfill_lax, LaxRepair, UPGRADE_ACTOR};
    let f = fixture();
    // No correction first: every fixture fact is unrecorded, as facts from before floors were recorded are.
    let accepted = add_accepted(&f, ACCEPTED);
    let source = bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap");
    file(&f, SECRET, with(source & !63, Some(48), None, None), 0);
    let ids: Vec<&str> = REGRADED.iter().chain(UNTOUCHED.iter()).copied().chain([ACCEPTED, SECRET]).collect();
    let before: BTreeMap<&str, _> = ids.iter().map(|id| (*id, row(&f.storage, "kg_facts", id))).collect();
    // Raise the source behind the re-grade's back, as an estate from before floors were recorded holds it.
    let raised = with(source, Some(16), None, Some(4));
    f.storage.row_store().update("drawers", BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(raised))]),
        &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(f.source.id.clone()))).unwrap();
    assert_eq!(backfill_lax(f.storage.as_ref(), 1_800_000_000_000).unwrap().regraded, REGRADED.len() + 1);
    for id in REGRADED {
        let fact = row(&f.storage, "kg_facts", id);
        let prior = bits(&before[id], "adjectiveBitmap");
        assert_eq!(bits(&fact, "adjectiveBitmap"), stricter(prior, raised), "{id}: the stricter of each field");
        assert_eq!(KGFact::access_floor_of(bits(&fact, "operationalBitmap")), Some(LAXEST_ACCESS),
            "{id}: laxer than its source everywhere, so no field is floored");
        let regrade = regrade_events(&f, id);
        assert!(regrade.len() == 1 && regrade[0].actor == UPGRADE_ACTOR, "{id}: one event");
    }
    let secret_row = row(&f.storage, "kg_facts", SECRET);
    let secret = bits(&secret_row, "adjectiveBitmap");
    assert_eq!((secret >> 6) & 63, 48, "a fact stricter than its source is never loosened");
    assert_eq!((secret >> 18) & 63, 4, "and takes the source's stricter trust");
    assert_eq!(KGFact::access_floor_of(bits(&secret_row, "operationalBitmap")), Some(with(0, Some(48), Some(0), Some(0))),
        "its floor is the field it holds stricter than its source");
    for id in UNTOUCHED.iter().copied().chain([ACCEPTED]) {
        assert_eq!(row(&f.storage, "kg_facts", id), before[id], "{id}: not this step's");
    }
    assert_eq!(bits(&before[ACCEPTED], "adjectiveBitmap"), accepted);
    let counts: BTreeMap<&str, usize> = REGRADED.iter().copied().chain([SECRET]).map(|id| (id, events(&f, id).len())).collect();
    assert_eq!(backfill_lax(f.storage.as_ref(), 1_800_000_000_000).unwrap(), LaxRepair::default());
    for (id, count) in counts { assert_eq!(events(&f, id).len(), count, "{id}: the second run writes nothing"); }
}

#[test]
fn a_later_upgrade_never_re_derives_a_floor_this_build_recorded() {
    use locus_kit::fact_source_regrade::backfill_lax;
    let f = fixture();
    let source = bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap");
    let mut sent = record(&f.storage, "kg_facts", ACTIVE);
    sent.insert("id".into(), TypedValue::Text(SECRET.into()));
    sent.insert("adjectiveBitmap".into(), TypedValue::Bitmap(with(source & !63, Some(48), None, None)));
    sent.insert("operationalBitmap".into(), TypedValue::Bitmap(0));
    InboundSyncStorage::new(f.storage.clone(), crate::support::fixed_clock::fixed_clock()).row_store().insert_sync("kg_facts", sent).unwrap();
    backfill_lax(f.storage.as_ref(), 1_800_000_000_000).unwrap();
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Secret), None, MUTATE_NOW).unwrap();
    backfill_lax(f.storage.as_ref(), 1_800_000_000_000).unwrap();
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Normal), None, MUTATE_NOW).unwrap();
    let fact = row(&f.storage, "kg_facts", SECRET);
    assert_eq!((bits(&fact, "adjectiveBitmap") >> 6) & 63, 48, "still secret: its arrival floor survived the upgrade");
    assert_eq!(KGFact::access_floor_of(bits(&fact, "operationalBitmap")), Some(with(0, Some(48), Some(0), Some(0))));
}
