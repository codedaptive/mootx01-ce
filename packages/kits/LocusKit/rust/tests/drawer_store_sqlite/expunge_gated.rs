// codechi:test zit
//! Gated expunge: the tombstone, the zeroed content and bit 26, across the lineage.

use locus_kit::adjectives::{AdjectiveSensitivity, State};
use locus_kit::drawer_store::DrawerStore;
use uuid::Uuid;

use super::support::{NOW, TempDb, open_sqlite, sample_drawer};

#[test]
fn expunge_gated_tombstones_zeros_content_sets_bit_26() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let d = sample_drawer(
        "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa",
        "w",
        "k",
        "content-aaaa",
    );
    store.add_drawer(&d, NOW).unwrap();
    // seal_audit: true — direct-caller path, audit appended immediately.
    store
        .expunge_gated(
            "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa",
            "alice",
            Some("GDPR"),
            NOW + 500,
            true,
            AdjectiveSensitivity::Secret, false,
        )
        .unwrap();
    let after = store
        .get_drawer("aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa")
        .unwrap()
        .unwrap();
    assert_eq!(after.adjective_bitmap & 0x3F, State::Tombstoned.raw_value());
    assert_eq!(after.content, "");
    assert!(after.tombstoned_at.is_some());
    // bit 26 = dreaming_recalc_required — must be set on tombstone.
    assert_ne!(after.adjective_bitmap & (1 << 26), 0);
}

/// node-tree integrity conformance: create, supersede with a new row (same
/// lineage_id), expunge D2, verify D1 content is empty.
#[test]
fn lineage_wide_expunge_conformance_predecessor_content_zeroed() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let lineage = Uuid::new_v4();

    let mut d1 = sample_drawer(
        "11111111-1111-4111-8111-111111111111",
        "w", "r", "predecessor-content",
    );
    d1.lineage_id = lineage;
    store.add_drawer(&d1, NOW).unwrap();

    let mut d2 = sample_drawer(
        "22222222-2222-4222-8222-222222222222",
        "w", "r", "head-content",
    );
    d2.lineage_id = lineage;
    store.add_drawer(&d2, NOW + 100).unwrap();

    // Verify D1 is superseded.
    let d1_before = store
        .get_drawer("11111111-1111-4111-8111-111111111111")
        .unwrap()
        .unwrap();
    assert_eq!(
        d1_before.adjective_bitmap & 0x3F,
        State::Superseded.raw_value()
    );
    assert_eq!(d1_before.content, "predecessor-content");

    // Expunge the head.
    store
        .expunge_gated(
            "22222222-2222-4222-8222-222222222222",
            "test",
            Some("lineage conformance"),
            NOW + 200,
            true,
            AdjectiveSensitivity::Secret, false,
        )
        .unwrap();

    // Verify both are tombstoned with empty content.
    let head_after = store
        .get_drawer("22222222-2222-4222-8222-222222222222")
        .unwrap()
        .unwrap();
    assert_eq!(
        head_after.adjective_bitmap & 0x3F,
        State::Tombstoned.raw_value()
    );
    assert_eq!(head_after.content, "");

    let pred_after = store
        .get_drawer("11111111-1111-4111-8111-111111111111")
        .unwrap()
        .unwrap();
    assert_eq!(
        pred_after.adjective_bitmap & 0x3F,
        State::Tombstoned.raw_value(),
        "predecessor must be tombstoned after lineage-wide expunge"
    );
    assert_eq!(
        pred_after.content, "",
        "predecessor content must be empty after lineage-wide expunge"
    );
}
