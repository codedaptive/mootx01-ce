// codechi:test rit
//! How the repair reads a source's audit trail: planted events, grants and non-capture events.
//!
//! The floor against the source at filing time (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Upgrade)

use std::collections::BTreeMap;

use locus_kit::fact_source_regrade::LAXEST_ACCESS;
use locus_kit::kg_fact::KGFact;
use persistence_kit::*;
use uuid::Uuid;

use super::support::{
    OPEN, REGRADED, SECRET, bits, deliver_source, file_at, fixture, plant_event, record,
    regrade_events, row, trail_end, with,
};

#[test]
fn a_stray_planted_audit_event_never_clears_a_floor_the_repair_reads_against_the_source_today_instead() {
    use locus_kit::fact_source_regrade::{backfill_lax, LaxRepair, FLOOR_READ_TODAY_NOTE};
    let f = fixture();
    let filed = trail_end(&f) + 2_000;
    let source = bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap");
    assert_eq!((source >> 6) & 63, 0, "a normal source");
    file_at(&f, SECRET, with(source & !63, Some(48), None, None), filed);
    // A peer's replication delivers a capture claiming the source was secret a
    // second before the filing.
    let held = row(&f.storage, "drawers", &f.source.id);
    plant_event(&f, &f.source.id, None, with(source, Some(48), None, None), bits(&held, "operationalBitmap"),
        bits(&held, "provenance"), filed - 1_000);
    assert_eq!(backfill_lax(f.storage.as_ref(), 1_800_000_000_000).unwrap(), LaxRepair { regraded: 1, fell_back: 1, trail_cleared: 0, trail_cleared_fields: 0 },
        "the trail does not replay to the row, so the floor is read against the source today");
    let fact = row(&f.storage, "kg_facts", SECRET);
    assert_eq!(KGFact::access_floor_of(bits(&fact, "operationalBitmap")), Some(with(0, Some(48), Some(0), Some(0))),
        "the secret floor holds");
    assert!(regrade_events(&f, SECRET).last().and_then(|e| e.reason.clone()).unwrap_or_default().ends_with(FLOOR_READ_TODAY_NOTE));
    deliver_source(&f, with(source, None, None, Some(4)));
    assert_eq!((bits(&row(&f.storage, "kg_facts", SECRET), "adjectiveBitmap") >> 6) & 63, 48, "still secret after a cascade");
}

#[test]
fn a_read_under_a_grant_on_the_source_never_breaks_its_trail_reading_and_an_owner_named_like_it_is_still_read() {
    use locus_kit::fact_source_regrade::{backfill_lax, is_public, LaxRepair};
    let f = fixture();
    let filed = trail_end(&f) + 1_000;
    let source = bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap");
    assert!(!is_public(source), "a private source");
    file_at(&f, OPEN, source & !63, filed);
    // GeniusLocusKit records a sensitivity read under a grant on the drawer's
    // own row key with placeholder bitmaps (before and after 0).
    f.storage.audit_log().append(AuditEvent {
        event_id: Uuid::new_v4(), estate_uuid: Uuid::new_v4(),
        row_id: row_key_derivation::deterministic_row_key(&f.source.id),
        hlc: substrate_types::hlc::HLC::new(filed + 500, 0, 0), verb: "sensitivityReadUnderGrant".into(),
        before_adjective: Some(0), before_operational: Some(0), before_provenance: Some(0),
        after_adjective: 0, after_operational: 0, after_provenance: 0,
        before_lattice_anchor: None, after_lattice_anchor: 0, before_lattice_qid: None, after_lattice_qid: 0,
        actor: "sensitivity-audit".into(), reason: None,
    }).unwrap();
    // The relaxation, written by an owner whose name is one of the
    // observability actors: a real `mutate` event, which is read.
    let public = with(source, None, Some(32), None);
    let held = row(&f.storage, "drawers", &f.source.id);
    f.storage.row_store().update("drawers", BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(public))]),
        &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(f.source.id.clone()))).unwrap();
    f.storage.audit_log().append(AuditEvent {
        event_id: Uuid::new_v4(), estate_uuid: Uuid::new_v4(),
        row_id: row_key_derivation::deterministic_row_key(&f.source.id),
        hlc: substrate_types::hlc::HLC::new(filed + 1_000, 0, 7), verb: "mutate".into(),
        before_adjective: Some(source), before_operational: Some(bits(&held, "operationalBitmap")),
        before_provenance: Some(bits(&held, "provenance")),
        after_adjective: public, after_operational: bits(&held, "operationalBitmap"), after_provenance: bits(&held, "provenance"),
        before_lattice_anchor: None, after_lattice_anchor: 0, before_lattice_qid: None, after_lattice_qid: 0,
        actor: "grant-audit".into(), reason: None,
    }).unwrap();
    assert_eq!(backfill_lax(f.storage.as_ref(), 1_800_000_000_000).unwrap(), LaxRepair { regraded: REGRADED.len() + 1, fell_back: 0, trail_cleared: REGRADED.len() + 1, trail_cleared_fields: REGRADED.len() + 1 },
        "the observability event is skipped, so the trail still gives the access at filing and clears each private fact's exportability");
    assert_eq!(KGFact::access_floor_of(bits(&row(&f.storage, "kg_facts", OPEN), "operationalBitmap")), Some(LAXEST_ACCESS),
        "filed at its private source's access, the source made public since: no field floored");
}

#[test]
fn a_first_event_after_the_filing_that_is_not_a_capture_is_never_read_the_repair_reads_the_source_today() {
    use locus_kit::fact_source_regrade::{backfill_lax, LaxRepair, FLOOR_READ_TODAY_NOTE};
    let f = fixture();
    // A drawer a build that wrote no capture event left: its row with no audit
    // event.
    let bare = "00000000-0000-4000-8000-00000000d0a1";
    let mut drawer = record(&f.storage, "drawers", &f.source.id);
    drawer.insert("id".into(), TypedValue::Text(bare.into()));
    f.storage.row_store().insert("drawers", drawer).unwrap();
    let source = bits(&row(&f.storage, "drawers", bare), "adjectiveBitmap");
    assert_eq!((source >> 6) & 63, 0, "a normal source");
    let filed = trail_end(&f) + 1_000;
    let mut fact = KGFact::new(SECRET.into(), "s".into(), "p".into(), "o".into(), bare.into(), filed);
    fact.adjective_bitmap = with(source & !63, Some(48), None, None);
    f.estate.add_kg_fact(&fact).unwrap();
    // One event after the filing claims the drawer was secret before it and
    // normal after, ending at the row: a planted claim, or a real relaxation
    // the trail cannot check the start of. Either way it is not read.
    let held = row(&f.storage, "drawers", bare);
    plant_event(&f, bare, Some(with(source, Some(48), None, None)), source, bits(&held, "operationalBitmap"),
        bits(&held, "provenance"), filed + 1_000);
    assert_eq!(backfill_lax(f.storage.as_ref(), 1_800_000_000_000).unwrap(), LaxRepair { regraded: 1, fell_back: 1, trail_cleared: 0, trail_cleared_fields: 0 });
    assert_eq!(KGFact::access_floor_of(bits(&row(&f.storage, "kg_facts", SECRET), "operationalBitmap")),
        Some(with(0, Some(48), Some(0), Some(0))), "read against the source today: the secret floor holds");
    assert!(regrade_events(&f, SECRET).last().and_then(|e| e.reason.clone()).unwrap_or_default().ends_with(FLOOR_READ_TODAY_NOTE));
    // The note is stored in audit reasons; the bytes match the other port.
    assert_eq!(FLOOR_READ_TODAY_NOTE, "; floor read against the source today: the source's audit trail does not give its access at filing");
}
