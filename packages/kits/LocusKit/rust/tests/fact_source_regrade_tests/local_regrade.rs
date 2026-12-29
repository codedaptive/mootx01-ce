// codechi:test zit
//! A local correction of a source's sensitivity or trust re-grades its facts with
//! one event each, and a repeat is a no-op.

use std::collections::{BTreeMap, HashSet};

use locus_kit::adjectives::{AdjectiveSensitivity, Trust};
use locus_kit::fact_source_regrade::LAXEST_ACCESS;
use locus_kit::frames::MutationKind;
use locus_kit::kg_fact::KGFact;

use super::support::{ACCESS, MUTATE_NOW, OTHER_FACT, REGRADED, UNTOUCHED, bits, events, fixture, regrade_events, row};

#[test]
fn raising_a_sources_sensitivity_raises_its_facts_with_one_event_each_and_lowering_lowers_them() {
    let f = fixture();
    let before: BTreeMap<&str, _> = REGRADED.iter().chain(UNTOUCHED.iter()).map(|id| (*id, row(&f.storage, "kg_facts", id))).collect();

    f.estate.mutate_at(&f.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Restricted), None, MUTATE_NOW).unwrap();
    let raised = row(&f.storage, "drawers", &f.source.id);
    for id in REGRADED {
        let fact = row(&f.storage, "kg_facts", id);
        assert_eq!(bits(&fact, "adjectiveBitmap") & ACCESS, bits(&raised, "adjectiveBitmap") & ACCESS, "{id}: the access fields follow the source");
        assert_eq!(bits(&fact, "adjectiveBitmap") & !ACCESS, bits(&before[id], "adjectiveBitmap") & !ACCESS, "{id}: every other bit kept");
        assert_eq!(bits(&fact, "adjectiveBitmap") & 63, bits(&before[id], "adjectiveBitmap") & 63, "{id}: state field kept");
        assert_eq!(bits(&fact, "operationalBitmap") & !KGFact::ACCESS_FLOOR_MASK, bits(&before[id], "operationalBitmap"), "{id}: review and operational bits kept");
        assert_eq!(KGFact::access_floor_of(bits(&fact, "operationalBitmap")), Some(LAXEST_ACCESS),
            "{id}: filed under the source's own access, so no field is floored");
        assert_eq!(bits(&fact, "provenanceBitmap"), bits(&before[id], "provenanceBitmap"), "{id}: provenance kept");
        let regrade = regrade_events(&f, id);
        assert_eq!(regrade.len(), 1, "{id}: one audit event");
        assert_eq!(regrade[0].before_bitmaps.map(|b| b.0), Some(bits(&before[id], "adjectiveBitmap")));
        assert_eq!(regrade[0].after_bitmaps.0, bits(&fact, "adjectiveBitmap"));
    }
    for id in UNTOUCHED {
        assert_eq!(row(&f.storage, "kg_facts", id), before[id], "{id}: unchanged");
        assert!(events(&f, id).is_empty(), "{id}: no event");
    }
    // Each event has its own HLC: the audit cursor is exclusive across ties.
    let stamps: Vec<_> = REGRADED.iter().flat_map(|id| regrade_events(&f, id)).map(|e| e.hlc).collect();
    let distinct: HashSet<_> = stamps.iter().map(|h| (h.physical_time, h.logical_count, h.node_id)).collect();
    assert_eq!(distinct.len(), stamps.len());

    f.estate.mutate_at(&f.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Normal), None, MUTATE_NOW).unwrap();
    for id in REGRADED {
        assert_eq!(bits(&row(&f.storage, "kg_facts", id), "adjectiveBitmap"), bits(&before[id], "adjectiveBitmap"), "{id}: lowered back");
        assert_eq!(regrade_events(&f, id).len(), 2, "{id}: a second event");
    }
    for id in UNTOUCHED {
        assert_eq!(row(&f.storage, "kg_facts", id), before[id], "{id}: still unchanged");
    }
}

#[test]
fn a_trust_regrade_reaches_the_facts_the_same_way() {
    let f = fixture();
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectTrust(Trust::Derived), None, MUTATE_NOW).unwrap();
    let source = row(&f.storage, "drawers", &f.source.id);
    for id in REGRADED {
        assert_eq!(bits(&row(&f.storage, "kg_facts", id), "adjectiveBitmap") & ACCESS, bits(&source, "adjectiveBitmap") & ACCESS);
        assert_eq!(regrade_events(&f, id).len(), 1);
    }
    assert!(events(&f, OTHER_FACT).is_empty());
}

#[test]
fn a_second_identical_regrade_is_a_no_op_with_no_write_and_no_event() {
    let f = fixture();
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Elevated), None, MUTATE_NOW).unwrap();
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectTrust(Trust::Observed), None, MUTATE_NOW).unwrap();
    let source_events = events(&f, &f.source.id).len();
    let drawer = row(&f.storage, "drawers", &f.source.id);
    let facts: BTreeMap<&str, _> = REGRADED.iter().map(|id| (*id, (row(&f.storage, "kg_facts", id), events(&f, id).len()))).collect();

    f.estate.mutate_at(&f.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Elevated), None, MUTATE_NOW).unwrap();
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectTrust(Trust::Observed), None, MUTATE_NOW).unwrap();

    assert_eq!(events(&f, &f.source.id).len(), source_events, "no drawer event");
    assert_eq!(row(&f.storage, "drawers", &f.source.id), drawer, "no drawer write");
    for id in REGRADED {
        assert_eq!(events(&f, id).len(), facts[id].1, "{id}: no fact event");
        assert_eq!(row(&f.storage, "kg_facts", id), facts[id].0, "{id}: no fact write");
    }
}
