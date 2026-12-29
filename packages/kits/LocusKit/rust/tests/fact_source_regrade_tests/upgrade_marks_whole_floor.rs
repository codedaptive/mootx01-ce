// codechi:test rit
//! The upgrade's mark on a whole floor with no source: what it writes. One
//! behaviour's tests with the planted set and readers only they use, so the
//! file runs past 150 lines.
//!
//! A covered fact (active, pending or contested) whose `sourceDrawerID` is empty,
//! or names no drawer, has no source to derive its floor from. Such a fact can
//! hold a whole floor: bit 17 set, bit 36 clear. `backfill_lax` marks that stored
//! floor per field by setting bit 36 and nothing else. No field is derived,
//! relaxed or normalized, no source is invented, and the event is admitted through
//! the write gate on `Mutate` under the registered name, as every re-grade is.

use std::collections::{BTreeMap, HashSet};

use locus_kit::fact_source_regrade::VERB;
use locus_kit::kg_fact::KGFact;
use persistence_kit::*;

use super::support::{
    CONTESTED_RAW, FILED_ACCESS, FORBIDDEN_FLOOR_ACCESS, MARK_ACTIVE, MARK_PENDING_MISSING,
    MISSING_DRAWER, NO_SOURCE, PENDING_RAW, PER_FIELD_MARK, Planted, REGRADED, REVIEW_BITS,
    UNTOUCHED, audit_len, bits, events, fact_triple, fixture, mark_reason, plant_fact, record,
    regrade_events, whole_floor, with,
};

const MARK_PENDING: &str = "00000000-0000-4000-8000-00000000f1a2";
const MARK_CONTESTED: &str = "00000000-0000-4000-8000-00000000f1a3";
const MARK_ACTIVE_MISSING: &str = "00000000-0000-4000-8000-00000000f1a4";
const MARK_CONTESTED_MISSING: &str = "00000000-0000-4000-8000-00000000f1a6";
const MARK_FLAGS: &str = "00000000-0000-4000-8000-00000000f1a7";
const MARK_FORBIDDEN_FLOOR: &str = "00000000-0000-4000-8000-00000000f1a8";

/// The covered facts the mark writes: each covered state under an empty source and
/// under a missing drawer; a fact whose unrelated flags must survive; and a fact
/// whose stored floor is one I-22 forbids, which the mark keeps exactly as stored.
fn planted_marks() -> Vec<Planted> {
    let floor = whole_floor(FILED_ACCESS);
    vec![
        Planted { id: MARK_ACTIVE, source: NO_SOURCE, adjective: FILED_ACCESS, operational: floor, provenance: 0 },
        Planted { id: MARK_PENDING, source: NO_SOURCE, adjective: FILED_ACCESS | PENDING_RAW, operational: floor, provenance: 0 },
        Planted { id: MARK_CONTESTED, source: NO_SOURCE, adjective: FILED_ACCESS | CONTESTED_RAW, operational: floor, provenance: 0 },
        Planted { id: MARK_ACTIVE_MISSING, source: MISSING_DRAWER, adjective: FILED_ACCESS, operational: floor, provenance: 0 },
        Planted { id: MARK_PENDING_MISSING, source: MISSING_DRAWER, adjective: FILED_ACCESS | PENDING_RAW, operational: floor, provenance: 0 },
        Planted { id: MARK_CONTESTED_MISSING, source: MISSING_DRAWER, adjective: FILED_ACCESS | CONTESTED_RAW, operational: floor, provenance: 0 },
        // Flags the mark does not own: an adjective flag (bit 25), the provisional
        // bit and an extraction axis in the operational bitmap, and a provenance value.
        Planted { id: MARK_FLAGS, source: NO_SOURCE, adjective: FILED_ACCESS | (1 << 25), operational: floor | REVIEW_BITS, provenance: 0x2a },
        Planted { id: MARK_FORBIDDEN_FLOOR, source: NO_SOURCE, adjective: FILED_ACCESS, operational: whole_floor(FORBIDDEN_FLOOR_ACCESS), provenance: 0 },
    ]
}

/// The anchor a source-less event records: the udc and QID of no source, the
/// empty pair the arrival demotion also writes.
fn no_source_anchor() -> substrate_lib::verbs::LatticeAnchor {
    substrate_lib::verbs::LatticeAnchor::udc_qid("", "")
}

/// The stored columns of a fact row, except its operational bitmap.
fn without_operational(values: &BTreeMap<String, TypedValue>) -> BTreeMap<String, TypedValue> {
    values.iter().filter(|(key, _)| key.as_str() != "operationalBitmap").map(|(key, value)| (key.clone(), value.clone())).collect()
}

/// Each covered state, under an empty source and under a missing drawer, gets its
/// mark: bit 36 is the only bit that changes, the row's other columns are
/// byte-equal, and its one event carries the exact snapshots, the no-source anchor
/// and the literal reason. The fixture's own facts are not written, and a second
/// run writes nothing and counts nothing.
#[test]
fn the_upgrade_marks_each_covered_whole_floor_with_no_source_once_and_writes_nothing_else() {
    use locus_kit::fact_source_regrade::{backfill_lax, LaxRepair, UPGRADE_ACTOR};
    let f = fixture();
    let marks = planted_marks();
    for p in &marks {
        plant_fact(&f, p.id, p.source, p.adjective, p.operational, p.provenance);
    }
    let ids: Vec<&str> = marks.iter().map(|p| p.id).chain(REGRADED).chain(UNTOUCHED).collect();
    let before: BTreeMap<&str, BTreeMap<String, TypedValue>> =
        ids.iter().map(|id| (*id, record(&f.storage, "kg_facts", id))).collect();
    let events_before: BTreeMap<&str, usize> = ids.iter().map(|id| (*id, events(&f, id).len())).collect();
    let audit_before = audit_len(&f);

    let outcome = backfill_lax(f.storage.as_ref(), 1_800_000_000_000).unwrap();
    assert_eq!(outcome, LaxRepair { regraded: marks.len(), fell_back: 0, trail_cleared: 0, trail_cleared_fields: 0 },
        "each mark is one written fact; no floor was read today or cleared by a trail");
    let mut stamps = HashSet::new();
    for p in &marks {
        let id = p.id;
        let (adjective, operational, provenance) = fact_triple(&before[id]);
        let after = record(&f.storage, "kg_facts", id);
        assert_eq!(without_operational(&after), without_operational(&before[id]),
            "{id}: every column but the operational bitmap is byte-equal");
        assert_eq!(bits(&after, "operationalBitmap"), operational | PER_FIELD_MARK, "{id}: bit 36 is the only bit written");
        let stored = events(&f, id);
        assert_eq!(stored.len(), events_before[id] + 1, "{id}: one event");
        let event = stored.last().unwrap();
        assert_eq!(event.verb, VERB, "{id}: the registered name");
        assert_eq!(event.actor, UPGRADE_ACTOR, "{id}: the upgrade's actor");
        assert_eq!(event.row_id.0, row_key_derivation::deterministic_row_key(id).as_u128(), "{id}: the fact's row key");
        assert_eq!(event.before_bitmaps, Some((adjective, operational, provenance)), "{id}: before is the stored row");
        assert_eq!(event.after_bitmaps, (adjective, operational | PER_FIELD_MARK, provenance), "{id}: after is the row with bit 36");
        assert_eq!(event.before_lattice_anchor, Some(no_source_anchor()), "{id}: the no-source anchor before");
        assert_eq!(event.after_lattice_anchor, no_source_anchor(), "{id}: the no-source anchor after");
        assert_eq!(event.reason.as_deref(), Some(mark_reason(p.source).as_str()), "{id}: the reason, exactly");
        let recomputed = substrate_lib::audit_gate::content_id(event.estate_uuid, event.row_id, &event.hlc, VERB,
            event.after_bitmaps, no_source_anchor());
        assert_eq!(event.event_id, recomputed, "{id}: the id is the content id of the event's own fields");
        stamps.insert((event.hlc.physical_time, event.hlc.logical_count, event.hlc.node_id));
    }
    assert_eq!(stamps.len(), marks.len(), "each mark has its own HLC");
    let empty_id = regrade_events(&f, MARK_ACTIVE);
    assert_eq!(empty_id.last().unwrap().reason.as_deref(),
        Some("stored whole access floor marked per field without a source (sourceDrawerID: )"),
        "an empty source id prints as nothing between the colon and the parenthesis");
    let missing_id = regrade_events(&f, MARK_ACTIVE_MISSING);
    assert_eq!(missing_id.last().unwrap().reason.as_deref(),
        Some("stored whole access floor marked per field without a source (sourceDrawerID: 00000000-0000-4000-8000-00000000dead)"),
        "a missing drawer id prints in full");
    for id in REGRADED.iter().chain(UNTOUCHED.iter()).copied() {
        assert_eq!(record(&f.storage, "kg_facts", id), before[id], "{id}: the fixture's own facts are not this step's");
        assert_eq!(events(&f, id).len(), events_before[id], "{id}: no event");
    }
    let audit_after = audit_len(&f);
    assert_eq!(audit_after, audit_before + marks.len(), "the run appends one audit event per mark and no other");
    let after_first: BTreeMap<&str, BTreeMap<String, TypedValue>> =
        ids.iter().map(|id| (*id, record(&f.storage, "kg_facts", id))).collect();
    let events_first: BTreeMap<&str, usize> = ids.iter().map(|id| (*id, events(&f, id).len())).collect();
    assert_eq!(backfill_lax(f.storage.as_ref(), 1_800_000_000_000).unwrap(), LaxRepair::default(),
        "a second run counts nothing");
    for id in ids.iter().copied() {
        assert_eq!(record(&f.storage, "kg_facts", id), after_first[id], "{id}: a second run writes no row");
        assert_eq!(events(&f, id).len(), events_first[id], "{id}: a second run writes no event");
    }
    assert_eq!(audit_len(&f), audit_after, "a second run leaves the audit length as it was");
}

/// A private-only floor under elevated access and a floor with undeclared raws
/// retain their stored payloads. Deriving from the adjective or normalizing the
/// floor would change these vectors; marking must only add bit 36.
#[test]
fn the_upgrade_marks_a_private_only_floor_and_undeclared_floor_raws_as_stored() {
    use locus_kit::fact_source_regrade::{backfill_lax, LaxRepair, LAXEST_ACCESS};
    let f = fixture();
    let private_id = "00000000-0000-4000-8000-00000000f1b0";
    let arbitrary_id = "00000000-0000-4000-8000-00000000f1b1";
    let private_only = with(LAXEST_ACCESS, None, Some(0), None);
    // No sensitivity or trust floor: deriving from the elevated adjective
    // without a source would floor both instead of retaining this payload.
    plant_fact(&f, private_id, NO_SOURCE, with(0, Some(16), None, Some(2)),
        whole_floor(private_only) | REVIEW_BITS, 0);
    // Undeclared sensitivity 5, exportability 1 and trust 63 are stored bytes,
    // not an adjective the marker should decode or clamp.
    let undeclared = with(0, Some(5), Some(1), Some(63));
    plant_fact(&f, arbitrary_id, MISSING_DRAWER, with(PENDING_RAW, Some(16), None, None),
        whole_floor(undeclared) | REVIEW_BITS, 0);
    let ids = [private_id, arbitrary_id];
    let before: Vec<_> = ids.iter().map(|id| record(&f.storage, "kg_facts", id)).collect();
    let audit_before = audit_len(&f);
    assert_eq!(backfill_lax(f.storage.as_ref(), 1_800_000_000_000).unwrap(),
        LaxRepair { regraded: 2, ..LaxRepair::default() });
    for (index, id) in ids.iter().enumerate() {
        let after = record(&f.storage, "kg_facts", id);
        assert_eq!(without_operational(&after), without_operational(&before[index]));
        assert_eq!(bits(&after, "operationalBitmap"), bits(&before[index], "operationalBitmap") | PER_FIELD_MARK);
        assert_eq!(KGFact::access_floor_of(bits(&after, "operationalBitmap")),
            KGFact::access_floor_of(bits(&before[index], "operationalBitmap")));
        let stored = regrade_events(&f, id);
        assert_eq!(stored.len(), 1);
        let event = &stored[0];
        assert_eq!(event.before_bitmaps, Some(fact_triple(&before[index])));
        assert_eq!(event.after_bitmaps, fact_triple(&after));
        assert_eq!(event.reason.as_deref(), Some(mark_reason(if index == 0 { NO_SOURCE } else { MISSING_DRAWER }).as_str()));
    }
    assert_eq!(audit_len(&f), audit_before + 2);
    assert_eq!(backfill_lax(f.storage.as_ref(), 1_800_000_000_000).unwrap(), LaxRepair::default());
    assert_eq!(audit_len(&f), audit_before + 2);
}
