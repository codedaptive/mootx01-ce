// codechi:test rit
//! The upgrade's mark leaves alone what it does not cover, and a held source is re-derived instead.
//!
//! A covered fact (active, pending or contested) whose `sourceDrawerID` is empty,
//! or names no drawer, has no source to derive its floor from. Such a fact can
//! hold a whole floor: bit 17 set, bit 36 clear. `backfill_lax` marks that stored
//! floor per field by setting bit 36 and nothing else. No field is derived,
//! relaxed or normalized, no source is invented, and the event is admitted through
//! the write gate on `Mutate` under the registered name, as every re-grade is.

use std::collections::BTreeMap;

use locus_kit::fact_source_regrade::{floor_recorded_reason, recording_floor};
use locus_kit::kg_fact::KGFact;
use persistence_kit::*;
use substrate_types::RowState;

use super::support::{
    CONTESTED_RAW, FILED_ACCESS, HELD_FLOOR, MISSING_DRAWER, NO_SOURCE, PENDING_RAW, PER_FIELD_MARK,
    Planted, REVIEW_BITS, audit_len, bits, events, fixture, plant_fact, record, regrade_events, row,
    whole_floor, with,
};

const KEEP_NO_FLOOR: &str = "00000000-0000-4000-8000-00000000f1b1";
const KEEP_NO_FLOOR_MISSING: &str = "00000000-0000-4000-8000-00000000f1b2";
const KEEP_MARKED: &str = "00000000-0000-4000-8000-00000000f1b3";
const KEEP_MARKED_MISSING: &str = "00000000-0000-4000-8000-00000000f1b4";
const KEEP_ACCEPTED: &str = "00000000-0000-4000-8000-00000000f1b5";
const KEEP_WITHDRAWN: &str = "00000000-0000-4000-8000-00000000f1b6";

/// The facts the mark leaves alone: a covered fact with no recorded floor, one
/// already marked, and the states the mark does not cover (accepted and withdrawn).
fn untouched_planted() -> Vec<Planted> {
    let floor = whole_floor(FILED_ACCESS);
    vec![
        Planted { id: KEEP_NO_FLOOR, source: NO_SOURCE, adjective: FILED_ACCESS, operational: REVIEW_BITS, provenance: 0 },
        Planted { id: KEEP_NO_FLOOR_MISSING, source: MISSING_DRAWER, adjective: FILED_ACCESS | PENDING_RAW, operational: 0, provenance: 0 },
        Planted { id: KEEP_MARKED, source: NO_SOURCE, adjective: FILED_ACCESS, operational: floor | PER_FIELD_MARK, provenance: 0 },
        Planted { id: KEEP_MARKED_MISSING, source: MISSING_DRAWER, adjective: FILED_ACCESS | CONTESTED_RAW, operational: floor | PER_FIELD_MARK, provenance: 0 },
        // Accepted needs a canonical trust (raw 3, S-1). Withdrawn is raw 18.
        Planted { id: KEEP_ACCEPTED, source: NO_SOURCE, adjective: (3 << 18) | (RowState::Accepted as i64), operational: floor, provenance: 0 },
        Planted { id: KEEP_WITHDRAWN, source: MISSING_DRAWER, adjective: RowState::Withdrawn as i64, operational: floor, provenance: 0 },
    ]
}

/// The facts the mark does not write are byte-equal after the run and append no
/// event: a covered fact with no recorded floor, one already marked, an accepted
/// fact (not covered) and a withdrawn one. The run counts nothing.
#[test]
fn the_upgrade_mark_leaves_unfloored_marked_accepted_and_withdrawn_facts_as_they_are() {
    use locus_kit::fact_source_regrade::{backfill_lax, LaxRepair};
    let f = fixture();
    let kept = untouched_planted();
    for p in &kept {
        plant_fact(&f, p.id, p.source, p.adjective, p.operational, p.provenance);
    }
    let before: BTreeMap<&str, BTreeMap<String, TypedValue>> =
        kept.iter().map(|p| (p.id, record(&f.storage, "kg_facts", p.id))).collect();
    let events_before: BTreeMap<&str, usize> = kept.iter().map(|p| (p.id, events(&f, p.id).len())).collect();
    let audit_before = audit_len(&f);
    assert_eq!(backfill_lax(f.storage.as_ref(), 1_800_000_000_000).unwrap(), LaxRepair::default(),
        "none of these is a covered whole floor left to mark, so the run counts nothing");
    for p in &kept {
        let id = p.id;
        assert_eq!(record(&f.storage, "kg_facts", id), before[id], "{id}: untouched");
        assert_eq!(events(&f, id).len(), events_before[id], "{id}: no event");
    }
    assert_eq!(audit_len(&f), audit_before, "the audit length is unchanged");
}

/// A whole floor under a held source is re-derived per field by the repair, not
/// marked: one written fact, the derived floor, and the floor reason on its event,
/// never the mark's reason.
#[test]
fn a_whole_floor_under_a_held_source_is_re_derived_per_field_by_the_repair_and_never_takes_the_mark_reason() {
    use locus_kit::fact_source_regrade::{backfill_lax, LaxRepair, UPGRADE_ACTOR};
    let f = fixture();
    let source = bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap");
    // Filed elevated under the held source, with the whole floor recorded unmarked.
    let filed = with(source & !63, Some(16), None, None);
    plant_fact(&f, HELD_FLOOR, &f.source.id, filed, recording_floor(0, filed) & !PER_FIELD_MARK, 0);
    let before = record(&f.storage, "kg_facts", HELD_FLOOR);
    assert_eq!(backfill_lax(f.storage.as_ref(), 1_800_000_000_000).unwrap(),
        LaxRepair { regraded: 1, fell_back: 0, trail_cleared: 0, trail_cleared_fields: 0 },
        "the held fact is the one written fact; its source's trail reads at filing");
    let after = record(&f.storage, "kg_facts", HELD_FLOOR);
    assert_eq!(bits(&after, "adjectiveBitmap"), bits(&before, "adjectiveBitmap"), "held: its access is unchanged");
    assert_eq!(KGFact::access_floor_of(bits(&after, "operationalBitmap")), Some(with(0, Some(16), Some(32), Some(0))),
        "re-derived per field: only the elevated sensitivity is floored");
    assert_ne!(bits(&after, "operationalBitmap") & PER_FIELD_MARK, 0, "marked per field by the repair");
    let held_events = regrade_events(&f, HELD_FLOOR);
    let event = held_events.last().unwrap();
    assert_eq!(event.actor, UPGRADE_ACTOR, "the upgrade's actor");
    assert_eq!(event.reason.as_deref(), Some(floor_recorded_reason(&f.source.id).as_str()),
        "the floor reason, not the mark's");
}
