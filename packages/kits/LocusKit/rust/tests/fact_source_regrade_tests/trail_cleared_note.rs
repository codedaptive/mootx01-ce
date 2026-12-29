// codechi:test zit
//! The trail-cleared note names each floor field the filing reading cleared.
//!
//! The floor against the source at filing time (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Upgrade)

use locus_kit::fact_source_regrade::LAXEST_ACCESS;

use super::support::{SECRET, bits, file_at, fixture, plant_event, regrade_events, row, trail_end, with};

#[test]
fn the_trail_cleared_note_names_each_floor_field_the_filing_reading_cleared_in_field_order() {
    use locus_kit::fact_source_regrade::{trail_cleared_fields, trail_cleared_note, TRAIL_CLEARED_NOTE_PREFIX};
    // Today's reading floors restricted sensitivity, private exportability and
    // derived trust; the filing reading floors the trust alone.
    let today = with(LAXEST_ACCESS, Some(32), Some(0), Some(4));
    let filing = with(LAXEST_ACCESS, None, None, Some(4));
    assert_eq!(trail_cleared_fields(today, filing), vec!["sensitivity", "exportability"]);
    assert_eq!(trail_cleared_note(&trail_cleared_fields(today, filing)),
        "; floor fields cleared by the source's audit trail at filing: sensitivity, exportability");
    assert_eq!(TRAIL_CLEARED_NOTE_PREFIX, "; floor fields cleared by the source's audit trail at filing: ");
    // A field the filing reading floors and today's does not is added, not cleared.
    assert_eq!(trail_cleared_fields(filing, today), Vec::<&str>::new());
    assert_eq!(trail_cleared_fields(today, today), Vec::<&str>::new());
    assert_eq!(trail_cleared_fields(LAXEST_ACCESS, LAXEST_ACCESS), Vec::<&str>::new());
}

#[test]
fn a_consistent_forged_pair_that_clears_a_secret_floor_is_noted_naming_its_fields_and_counted_once() {
    use locus_kit::fact_source_regrade::{backfill_lax, LaxRepair, TRAIL_CLEARED_NOTE_PREFIX};
    let f = fixture();
    let filed = trail_end(&f) + 2_000;
    let source = bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap");
    assert_eq!((source >> 6) & 63, 0, "a normal source");
    file_at(&f, SECRET, with(source & !63, Some(48), None, None), filed);
    // A replicated pair that chains with the real trail and ends at the row:
    // the source secret from a second before the filing to half a second after.
    let held = row(&f.storage, "drawers", &f.source.id);
    let (operational, provenance) = (bits(&held, "operationalBitmap"), bits(&held, "provenance"));
    let secret = with(source, Some(48), None, None);
    plant_event(&f, &f.source.id, Some(source), secret, operational, provenance, filed - 1_000);
    plant_event(&f, &f.source.id, Some(secret), source, operational, provenance, filed + 500);
    assert_eq!(backfill_lax(f.storage.as_ref(), 1_800_000_000_000).unwrap(),
        LaxRepair { regraded: 1, fell_back: 0, trail_cleared: 1, trail_cleared_fields: 2 },
        "the forged reading clears the secret floor, and the repair counts it with the private exportability I-22 adds to it");
    let reason = regrade_events(&f, SECRET).last().and_then(|e| e.reason.clone()).unwrap_or_default();
    // Read today the floor is secret, and so private (I-22); read at filing it
    // holds neither.
    assert!(reason.ends_with(&format!("{TRAIL_CLEARED_NOTE_PREFIX}sensitivity, exportability")),
        "the note names both fields: {reason}");
    // The event carries the value a later floor-every-field repair restores.
    let event = regrade_events(&f, SECRET).pop().unwrap();
    assert_eq!((event.before_bitmaps.unwrap().0 >> 6) & 63, 48, "the before-adjective holds the secret sensitivity");
    assert_eq!(backfill_lax(f.storage.as_ref(), 1_800_000_000_000).unwrap(), LaxRepair::default(), "a second run is a no-op");
}
