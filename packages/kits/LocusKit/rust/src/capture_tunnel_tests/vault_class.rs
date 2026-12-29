// codechi:test zit
use super::support::{drawer_frame_with_flags, make_estate_with_store, NOW};
use crate::drawer_operational::{CaptureChannel, DrawerFeatureFlags};
use crate::drawer_store::DrawerStore;

/// A frame's vault-class bit 30 passes the capture seam (`CAPTURE_MASK`) into
/// the stored row AND the sealed capture event (its `vault_class` vocabulary
/// slot); a derived bit a frame sets (27, SPAN_INDEXED) is dropped.
#[test]
fn capture_keeps_vault_class_bit_30_in_the_row_and_the_sealed_event() {
    let (estate, store) = make_estate_with_store();
    let flags = DrawerFeatureFlags::IS_VAULT_CLASS | DrawerFeatureFlags::HAS_LINKS | DrawerFeatureFlags::SPAN_INDEXED;
    let drawer = estate.capture(drawer_frame_with_flags("vault note", flags), NOW).unwrap();
    let loaded = store.get_drawer(&drawer.id).unwrap().unwrap();
    assert!(loaded.is_vault_class());
    assert!(!loaded.is_span_indexed(), "a frame never sets a derived bit");
    assert_eq!(loaded.operational_bitmap & DrawerFeatureFlags::IS_LOCKED_ZONE, 0);
    let events = store.audit_events_for_row(&drawer.id).unwrap();
    let capture = events.first().expect("a capture event");
    assert_ne!(capture.after_bitmaps.1 & DrawerFeatureFlags::IS_VAULT_CLASS, 0, "the sealed capture event records the vault-class mark");
    assert_eq!(capture.after_bitmaps.1, loaded.operational_bitmap);
}

/// `capture_batch` keeps a frame's vault-class bit 30 through the same
/// `CAPTURE_MASK`.
#[test]
fn capture_batch_keeps_vault_class_bit_30() {
    let (estate, store) = make_estate_with_store();
    let flags = DrawerFeatureFlags::IS_VAULT_CLASS | DrawerFeatureFlags::FACTS_EXTRACTED;
    let drawers = estate.capture_batch(vec![drawer_frame_with_flags("batched vault note", flags)], NOW).unwrap();
    let loaded = store.get_drawer(&drawers[0].id).unwrap().unwrap();
    assert!(loaded.is_vault_class());
    assert!(!loaded.are_facts_extracted());
}

/// A gated operational write whose value lacks bit 30 keeps a held mark
/// (LOCUSKIT_SPEC § operationalBitmap bit 30).
#[test]
fn a_gated_operational_write_keeps_a_held_vault_class_bit() {
    let (estate, store) = make_estate_with_store();
    let drawer = estate.capture(drawer_frame_with_flags("vault note", DrawerFeatureFlags::IS_VAULT_CLASS), NOW).unwrap();
    store.mutate_operational(&drawer.id, DrawerFeatureFlags::IS_PINNED, "test", None, NOW + 1).unwrap();
    let loaded = store.get_drawer(&drawer.id).unwrap().unwrap();
    assert!(loaded.is_vault_class(), "the held mark stays");
    assert!(loaded.has_feature_flag(DrawerFeatureFlags::IS_PINNED), "the requested change still lands");
    let events = store.audit_events_for_row(&drawer.id).unwrap();
    assert_ne!(events.last().unwrap().after_bitmaps.1 & DrawerFeatureFlags::IS_VAULT_CLASS, 0);
}

/// A gated operational write that moves an unmarked vault-import drawer
/// (channel ImportedFile, actor not the JSON or palace importer) to another
/// channel sets bit 30 rather than take it out of the rule.
#[test]
fn a_gated_write_that_moves_an_unmarked_vault_import_drawer_off_its_channel_marks_it() {
    let (estate, store) = make_estate_with_store();
    let mut frame = drawer_frame_with_flags("vault note", 0);
    frame.channel = CaptureChannel::ImportedFile;
    frame.added_by = "vault-author".into();
    let drawer = estate.capture(frame, NOW).unwrap();
    assert!(!store.get_drawer(&drawer.id).unwrap().unwrap().is_vault_class(), "stored unmarked");
    store.mutate_operational(&drawer.id, DrawerFeatureFlags::IS_PINNED, "test", None, NOW + 1).unwrap();
    let loaded = store.get_drawer(&drawer.id).unwrap().unwrap();
    assert_eq!(loaded.capture_channel(), CaptureChannel::Typed);
    assert!(loaded.is_vault_class(), "moved off the channel, marked");
}
