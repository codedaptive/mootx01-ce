// codechi:test rit
//! The upgrade repair re-derives a recorded all-field floor per field and keeps a
//! demoted fact's floor whole, once.
//!
//! The filed-access floor (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor and Upgrade)

use std::collections::BTreeMap;

use locus_kit::adjectives::{AdjectiveSensitivity, Trust};
use locus_kit::fact_source_regrade::{floor_recorded_reason, recording_floor, LAXEST_ACCESS};
use locus_kit::frames::MutationKind;
use locus_kit::kg_fact::KGFact;
use persistence_kit::*;

use super::support::{
    ACCEPTED, ACCESS, MUTATE_NOW, add_accepted, bits, events, file_at, fixture, regrade_events, row,
    stage_source_change, trail_end, with,
};

#[test]
fn the_upgrade_repair_re_derives_a_recorded_all_field_floor_per_field_and_keeps_a_demoted_facts_floor_whole_once() {
    use locus_kit::fact_source_regrade::{backfill_lax, LaxRepair, UPGRADE_ACTOR};
    let f = fixture();
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectTrust(Trust::Canonical), None, MUTATE_NOW).unwrap();
    let accepted = add_accepted(&f, ACCEPTED);
    let unrecorded_demoted = "00000000-0000-4000-8000-00000000f0b3";
    add_accepted(&f, unrecorded_demoted);
    // A tightening demotes the accepted fact (its floor is the accepted access)
    // and a relaxation follows, as on a dev estate.
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Elevated), None, MUTATE_NOW).unwrap();
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Normal), None, MUTATE_NOW).unwrap();
    let demoted_operational = bits(&row(&f.storage, "kg_facts", ACCEPTED), "operationalBitmap");
    assert_eq!(KGFact::access_floor_of(demoted_operational), Some(accepted & ACCESS));
    let set_operational = |id: &str, operational: i64| {
        f.storage.row_store().update("kg_facts",
            BTreeMap::from([("operationalBitmap".to_string(), TypedValue::Bitmap(operational))]),
            &StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text(id.into()))).unwrap();
    };
    // A floor recorded whole (bit 36 clear), and a demotion with no floor recorded.
    set_operational(ACCEPTED, demoted_operational & !KGFact::ACCESS_FLOOR_PER_FIELD_FLAG);
    set_operational(unrecorded_demoted, demoted_operational & !KGFact::ACCESS_FLOOR_MASK);
    let source = bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap");
    // A floor recorded whole: bit 17 set, bit 36 clear.
    let plant = |id: &str, floor_access: i64| {
        set_operational(id, recording_floor(0, floor_access) & !KGFact::ACCESS_FLOOR_PER_FIELD_FLAG);
    };
    // Held: filed private with the all-field floor recorded as its filed
    // access, and the source made public since by an audited write with no
    // cascade (the floor stopped it). The source's trail at the fact's filing
    // is its last correction: private, the fact's own access.
    let held = "00000000-0000-4000-8000-00000000f0b1";
    let filed = trail_end(&f) + 1_000;
    file_at(&f, held, source & !63, filed);
    plant(held, source);
    let public_source = with(source, None, Some(32), None);
    stage_source_change(&f, &f.source.id, public_source, filed + 1_000);
    // Cleared: filed public under the public source, the all-field floor
    // recorded as that access.
    let cleared = "00000000-0000-4000-8000-00000000f0b2";
    file_at(&f, cleared, public_source & !63, filed + 2_000);
    plant(cleared, public_source);
    let ids = [held, cleared, ACCEPTED, unrecorded_demoted];
    let before: BTreeMap<&str, _> = ids.iter().map(|id| (*id, row(&f.storage, "kg_facts", id))).collect();
    assert_eq!(backfill_lax(f.storage.as_ref(), 1_800_000_000_000).unwrap(), LaxRepair { regraded: 4, fell_back: 0, trail_cleared: 1, trail_cleared_fields: 1 },
        "the two re-derived floors, the demoted floor marked, the unrecorded demotion's floor recorded; held's private exportability cleared by the trail");
    let held_row = row(&f.storage, "kg_facts", held);
    assert_eq!(bits(&held_row, "adjectiveBitmap"), bits(&before[held], "adjectiveBitmap"), "held: its access is not loosened");
    assert_eq!(KGFact::access_floor_of(bits(&held_row, "operationalBitmap")), Some(LAXEST_ACCESS),
        "held: filed at its source's access at filing time, so no field is floored");
    let cleared_row = row(&f.storage, "kg_facts", cleared);
    assert_eq!(bits(&cleared_row, "adjectiveBitmap"), bits(&before[cleared], "adjectiveBitmap"));
    assert_eq!(KGFact::access_floor_of(bits(&cleared_row, "operationalBitmap")), Some(LAXEST_ACCESS),
        "cleared: no field stricter than the source");
    for id in [held, cleared] {
        let event = regrade_events(&f, id).pop().unwrap();
        // Held: read against the public source today, its private exportability
        // would be floored; the trail cleared it, and the note names it.
        let note = if id == held { "; floor fields cleared by the source's audit trail at filing: exportability" } else { "" };
        assert!(event.actor == UPGRADE_ACTOR && event.reason.as_deref() == Some(format!("{}{note}", floor_recorded_reason(&f.source.id)).as_str()),
            "{id}: one event naming the floor re-derivation, and on held the field the trail cleared");
        assert_eq!(event.before_bitmaps.map(|b| b.1), Some(bits(&before[id], "operationalBitmap")));
        assert_eq!(event.after_bitmaps.1, bits(&row(&f.storage, "kg_facts", id), "operationalBitmap"));
    }
    for id in [ACCEPTED, unrecorded_demoted] {
        let demoted = row(&f.storage, "kg_facts", id);
        assert_eq!(bits(&demoted, "adjectiveBitmap"), bits(&before[id], "adjectiveBitmap"), "{id}: access unchanged");
        assert_eq!(KGFact::access_floor_of(bits(&demoted, "operationalBitmap")), Some(accepted & ACCESS),
            "{id}: the demoted fact's floor is its accepted access, whole");
        assert_ne!(bits(&demoted, "operationalBitmap") & KGFact::ACCESS_FLOOR_PER_FIELD_FLAG, 0, "{id}: marked per field");
    }
    let counts: BTreeMap<&str, usize> = ids.iter().map(|id| (*id, events(&f, id).len())).collect();
    assert_eq!(backfill_lax(f.storage.as_ref(), 1_800_000_000_000).unwrap(), LaxRepair::default());
    for (id, count) in counts { assert_eq!(events(&f, id).len(), count, "{id}: the second run writes nothing"); }
    // A relaxation below the accepted trust never takes a demoted fact below it.
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectTrust(Trust::Observed), None, MUTATE_NOW).unwrap();
    for id in [ACCEPTED, unrecorded_demoted] {
        assert!((bits(&row(&f.storage, "kg_facts", id), "adjectiveBitmap") >> 18) & 63 >= (accepted >> 18) & 63,
            "{id}: never less trusted than it was accepted");
    }
}
