// codechi:test rit
//! The upgrade repair reads each floor against its source at filing time.
//!
//! The floor against the source at filing time (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Upgrade)

use std::collections::BTreeMap;

use locus_kit::adjectives::Trust;
use locus_kit::fact_source_regrade::LAXEST_ACCESS;
use locus_kit::frames::MutationKind;
use locus_kit::kg_fact::KGFact;
use persistence_kit::*;

use super::support::{
    ACCESS, MUTATE_NOW, NOW, OTHER_FACT, REGRADED, bits, events, file_at, fixture, regrade_events,
    regrade_source, row, stage_source_change, trail_end, with,
};

#[test]
fn the_upgrade_repair_reads_each_floor_against_its_source_at_filing_time_and_counts_the_fallbacks_once() {
    use locus_kit::fact_source_regrade::{backfill_lax, is_public, LaxRepair, FLOOR_READ_TODAY_NOTE, TRAIL_CLEARED_NOTE_PREFIX};
    let f = fixture();
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectTrust(Trust::Canonical), None, MUTATE_NOW).unwrap();
    // Filed after the canonical correction, the source changed after that.
    let filed = trail_end(&f) + 1_000;
    let source = bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap");
    assert!(!is_public(source) && (source >> 18) & 63 == 3, "private and canonical");
    let trail = f.storage.audit_log().events_for_row(row_key_derivation::deterministic_row_key(&f.source.id)).unwrap();
    let captured = trail[0].after_adjective;
    assert!(trail[0].before_adjective.is_none() && trail[0].hlc.physical_time > NOW - 1_000, "the capture event comes first");
    // Relaxed: filed at its source's access. Strict: filed derived (trust 4),
    // stricter than the canonical source. Early: filed at the captured access
    // before the capture event's stamp (a store clock running ahead). Tied:
    // filed at the canonical access in the millisecond of the change below.
    let (relaxed, strict, early, tied) = ("00000000-0000-4000-8000-00000000f0c1", "00000000-0000-4000-8000-00000000f0c2",
        "00000000-0000-4000-8000-00000000f0c3", "00000000-0000-4000-8000-00000000f0c4");
    file_at(&f, relaxed, source & !63, filed);
    file_at(&f, strict, with(source & !63, None, None, Some(4)), filed);
    file_at(&f, early, captured & !63, NOW - 1_000);
    file_at(&f, tied, source & !63, filed + 1_000);
    // After filing, the source is made public and derived (trust 4), audited, and
    // nothing cascaded.
    let changed = with(source, None, Some(32), Some(4));
    stage_source_change(&f, &f.source.id, changed, filed + 1_000);
    // Unaudited: the other drawer was raised to elevated by a write with no
    // audit event, so its trail does not replay to its row; its two facts are
    // read against it today.
    let other_id = text_of(&row(&f.storage, "kg_facts", OTHER_FACT), "sourceDrawerID");
    let other = bits(&row(&f.storage, "drawers", &other_id), "adjectiveBitmap");
    let unaudited = "00000000-0000-4000-8000-00000000f0c5";
    let mut fact = KGFact::new(unaudited.into(), "s".into(), "p".into(), "o".into(), other_id.clone(), filed);
    fact.adjective_bitmap = with(other & !63, Some(48), None, None);
    f.estate.add_kg_fact(&fact).unwrap();
    f.storage.row_store().update("drawers", BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(with(other, Some(16), None, None)))]),
        &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(other_id.clone()))).unwrap();
    let repaired = backfill_lax(f.storage.as_ref(), 1_800_000_000_000).unwrap();
    // The four fixture facts were re-graded live by the canonical correction
    // (their floors carry bit 36) and now take the derived trust.
    assert_eq!(repaired, LaxRepair { regraded: REGRADED.len() + 6, fell_back: 2, trail_cleared: 3, trail_cleared_fields: 3 },
        "the unaudited drawer's two facts fell back; the trail cleared the private exportability of relaxed, strict and early");
    let floor_of = |id: &str| KGFact::access_floor_of(bits(&row(&f.storage, "kg_facts", id), "operationalBitmap"));
    let adjective_of = |id: &str| bits(&row(&f.storage, "kg_facts", id), "adjectiveBitmap");
    assert_eq!(floor_of(relaxed), Some(LAXEST_ACCESS),
        "relaxed: equal to its source at filing, so no field is floored though it is private under a public source today");
    assert_eq!(floor_of(strict), Some(with(LAXEST_ACCESS, None, None, Some(4))),
        "strict: the trust it was filed stricter than its source at filing stays floored, though the source has met it");
    assert_eq!(floor_of(early), Some(LAXEST_ACCESS),
        "early: read at the first event, the capture, not today, so its private exportability is not floored");
    assert_eq!(floor_of(tied), Some(with(LAXEST_ACCESS, None, Some(0), None)),
        "tied: a change in the filing's millisecond counts as before it, so private is floored under the public source");
    assert_eq!(floor_of(unaudited), Some(with(0, Some(48), Some(0), Some(0))),
        "unaudited: read against the source today: secret and private");
    for id in [relaxed, strict, early, tied, unaudited] {
        assert_ne!(bits(&row(&f.storage, "kg_facts", id), "operationalBitmap") & KGFact::ACCESS_FLOOR_PER_FIELD_FLAG, 0,
            "{id}: marked per field, so a later upgrade never re-derives it");
        assert!(!is_public(adjective_of(id)), "{id}: the repair never loosens");
        let note = regrade_events(&f, id).last().and_then(|e| e.reason.clone()).unwrap_or_default();
        assert_eq!(note.ends_with(FLOOR_READ_TODAY_NOTE), id == unaudited, "{id}: the note names a floor read today");
        // Read against the source today, relaxed, strict and early would floor
        // their private exportability under the public source; the trail
        // cleared it, and the note names that field. Tied keeps it floored and
        // unaudited read today: neither carries the note.
        let cleared = [relaxed, strict, early].contains(&id);
        assert_eq!(note.ends_with("; floor fields cleared by the source's audit trail at filing: exportability"), cleared,
            "{id}: the note names the field the trail cleared");
        assert_eq!(note.contains(TRAIL_CLEARED_NOTE_PREFIX), cleared, "{id}: one note, only on a cleared field");
    }
    // A second run writes nothing and counts nothing.
    let ids: Vec<&str> = REGRADED.iter().copied().chain([relaxed, strict, early, tied, unaudited, OTHER_FACT]).collect();
    let counts: BTreeMap<&str, usize> = ids.iter().map(|id| (*id, events(&f, id).len())).collect();
    assert_eq!(backfill_lax(f.storage.as_ref(), 1_800_000_000_000).unwrap(), LaxRepair::default());
    for (id, count) in counts { assert_eq!(events(&f, id).len(), count, "{id}: the second run writes nothing"); }
    // The relaxed fact follows its source both ways; the strict one keeps its trust.
    regrade_source(&f, "local", with(changed, None, None, Some(3)));
    assert_eq!(adjective_of(relaxed) & ACCESS, with(changed, None, None, Some(3)) & ACCESS,
        "relaxed: public and canonical, as its source");
    let strict_now = adjective_of(strict);
    assert!(is_public(strict_now), "strict: public, as its source");
    assert_eq!((strict_now >> 18) & 63, 4, "strict: still derived, its floored field");
    assert!(!is_public(adjective_of(tied)), "tied: still private, its floored field");
    regrade_source(&f, "local", with(changed, None, Some(0), Some(3)));
    assert!(!is_public(adjective_of(relaxed)), "relaxed: private again, as its source");
}

/// A fact row's text column.
fn text_of(row: &BTreeMap<String, TypedValue>, column: &str) -> String {
    match row.get(column) { Some(TypedValue::Text(v)) => v.clone(), _ => String::new() }
}
