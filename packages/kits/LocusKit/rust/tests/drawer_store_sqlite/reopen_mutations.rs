// codechi:test zit
//! Bitmap mutations, supersession and audit events survive a reopen from disk.

use locus_kit::adjectives::State;
use locus_kit::drawer_store::DrawerStore;
use uuid::Uuid;

use super::support::{NOW, TempDb, open_sqlite, sample_drawer};

#[test]
fn bitmap_mutation_survives_reopen() {
    let db = TempDb::new();
    // Use DrawerFeatureFlags::HAS_ATTACHMENTS (bit 12 = 0x1000). This sits
    // in the unconstrained `feature_flags` slot (bits 12-23), so the gate
    // accepts it regardless of the capture_channel and content_kind slots
    // (both remain 0 = Typed / Prose, which are legal values).
    let valid_op_bitmap = 1_i64 << 12; // HAS_ATTACHMENTS bit only
    {
        let store = open_sqlite(db.path());
        let d = sample_drawer("11111111-1111-4111-8111-111111111111", "w", "k", "hi");
        store.add_drawer(&d, NOW).unwrap();
        store
            .mutate_operational(
                "11111111-1111-4111-8111-111111111111",
                valid_op_bitmap,
                "alice",
                None,
                NOW + 1,
            )
            .unwrap();
    }
    let store2 = open_sqlite(db.path());
    let back = store2
        .get_drawer("11111111-1111-4111-8111-111111111111")
        .unwrap()
        .unwrap();
    // Bits 27-30 are declared vocabulary slots; drawer_values does not OR in
    // bit 27 at persist time. sample_drawer starts with operational = 0.
    // mutate_operational(valid_op_bitmap) writes all declared slots from
    // valid_op_bitmap onto the prior (0), yielding valid_op_bitmap exactly.
    assert_eq!(back.operational_bitmap, valid_op_bitmap);
}

#[test]
fn supersession_cascade_survives_reopen() {
    let db = TempDb::new();
    let lineage = Uuid::new_v4();
    {
        let store = open_sqlite(db.path());
        let mut prior = sample_drawer("11111111-1111-4111-8111-111111111111", "w", "k", "v1");
        prior.lineage_id = lineage;
        let mut next = sample_drawer("22222222-2222-4222-8222-222222222222", "w", "k", "v2");
        next.lineage_id = lineage;
        next.filed_at = NOW + 100;
        store.add_drawer(&prior, NOW).unwrap();
        store.add_drawer(&next, NOW + 100).unwrap();
    }
    // Reopen and verify the predecessor's state was persisted.
    let store2 = open_sqlite(db.path());
    let prior_back = store2
        .get_drawer("11111111-1111-4111-8111-111111111111")
        .unwrap()
        .unwrap();
    assert_eq!(
        prior_back.adjective_bitmap & 0x3F,
        State::Superseded.raw_value(),
        "predecessor state must survive disk round-trip"
    );
}

#[test]
fn audit_events_survive_reopen() {
    let db = TempDb::new();
    // Use DrawerFeatureFlags::HAS_VOICE (bit 13 = 0x2000), which sits
    // in the unconstrained `feature_flags` slot (bits 12-23). This avoids
    // triggering the gate's `capture_channel` range check (bits 0-5 stay
    // at 0 = Typed, a legal value).
    let valid_op_bitmap = 1_i64 << 13; // HAS_VOICE bit only
    {
        let store = open_sqlite(db.path());
        let d = sample_drawer("11111111-1111-4111-8111-111111111111", "w", "k", "hi");
        store.add_drawer(&d, NOW).unwrap();
        store
            .mutate_operational(
                "11111111-1111-4111-8111-111111111111",
                valid_op_bitmap,
                "alice",
                None,
                NOW + 1,
            )
            .unwrap();
    }
    let store2 = open_sqlite(db.path());
    let events = store2
        .audit_events_for_row("11111111-1111-4111-8111-111111111111")
        .unwrap();
    // Capture event + operational mutation event = 2.
    assert_eq!(events.len(), 2, "audit events must survive disk round-trip");
}
