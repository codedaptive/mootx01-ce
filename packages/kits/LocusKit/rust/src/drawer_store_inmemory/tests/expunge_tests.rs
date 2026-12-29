// codechi:test rit
//! The gated expunge (`expunge_gated`): bit 26, the bits it keeps, and its S-3 and absent-row refusals.
use super::*;

// -----------------------------------------------------------------
// Expunge verb coverage (cookbook §10.5 + §9.5.1).
// -----------------------------------------------------------------

#[test]
fn expunge_gated_tombstones_sets_bit_26_zeros_content_stamps_tombstoned_at() {
    let store = open_store();
    let d = sample_drawer(
        "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa",
        "w",
        "k",
        "content-aaaa",
    );
    store.add_drawer(&d, NOW).unwrap();

    // Before: active, content non-empty, no tombstone, bit 26 clear.
    let before = store
        .get_drawer("aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa")
        .unwrap()
        .unwrap();
    assert_eq!(before.adjective_bitmap & 0x3F, State::Active.raw_value());
    assert_eq!(before.content, "content-aaaa");
    assert!(before.tombstoned_at.is_none());
    assert_eq!(before.adjective_bitmap & (1 << 26), 0);

    // seal_audit: true — direct-caller path, audit appended immediately.
    store
        .expunge_gated(
            "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa",
            "alice",
            Some("GDPR delete request 2026-05-29"),
            NOW + 500,
            true,
            crate::adjectives::AdjectiveSensitivity::Secret, false,
        )
        .unwrap();

    let after = store
        .get_drawer("aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa")
        .unwrap()
        .unwrap();
    assert_eq!(after.adjective_bitmap & 0x3F, State::Tombstoned.raw_value());
    assert_eq!(after.content, "");
    assert!(after.tombstoned_at.is_some());
    assert_ne!(
        after.adjective_bitmap & (1 << 26),
        0,
        "dreaming_recalc_required (bit 26) must be set on tombstone via expunge"
    );
}

#[test]
fn expunge_gated_preserves_bits_24_and_25_when_setting_bit_26() {
    let store = open_store();
    let mut d = sample_drawer("aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa", "w", "k", "hi");
    // Bit 24 = state_extension; bit 25 = lineage_clustering.
    // Both pre-set on the captured row. Expunge must preserve them
    // and add bit 26 on top.
    d.adjective_bitmap = (1 << 24) | (1 << 25);
    store.add_drawer(&d, NOW).unwrap();

    // seal_audit: true — direct-caller path, audit appended immediately.
    store
        .expunge_gated(
            "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa",
            "alice",
            None,
            NOW + 500,
            true,
            crate::adjectives::AdjectiveSensitivity::Secret, false,
        )
        .unwrap();
    let after = store
        .get_drawer("aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa")
        .unwrap()
        .unwrap();
    assert_ne!(after.adjective_bitmap & (1 << 24), 0);
    assert_ne!(after.adjective_bitmap & (1 << 25), 0);
    assert_ne!(after.adjective_bitmap & (1 << 26), 0);
}

#[test]
fn expunge_gated_rejects_accepted_row_per_s3() {
    let store = open_store();
    let mut d = sample_drawer("bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb", "w", "k", "hi");
    // Trust=Canonical (raw 3) at shift 18 satisfies S-1, so the
    // promote to Accepted succeeds. Then we attempt the expunge, which
    // must fail: S-3 refuses a drawer that was ever accepted before the
    // gate is reached (LOCUSKIT_SPEC § S-3 protects the row), and the table has no
    // (accepted, tombstone) edge either (cookbook §9.5 S-3).
    d.adjective_bitmap = 3 << 18;
    store.add_drawer(&d, NOW).unwrap();
    store
        .mutate_state(
            "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb",
            State::Accepted,
            RowVerb::Promote,
            "alice",
            None,
            NOW + 100,
        )
        .unwrap();

    let err = store
        .expunge_gated(
            "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb",
            "alice",
            None,
            NOW + 200,
            true,
            crate::adjectives::AdjectiveSensitivity::Secret, false,
        )
        .unwrap_err();
    assert_ever_accepted_refusal(err, State::Accepted);

    // Row state must be unchanged; bit 26 must still be clear.
    let after = store
        .get_drawer("bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb")
        .unwrap()
        .unwrap();
    assert_eq!(after.adjective_bitmap & 0x3F, State::Accepted.raw_value());
    assert_eq!(after.adjective_bitmap & (1 << 26), 0);
}

#[test]
fn expunge_gated_rejects_absent_row() {
    let store = open_store();
    let err = store
        .expunge_gated(
            "cccccccc-cccc-4ccc-8ccc-cccccccccccc",
            "alice",
            None,
            NOW + 100,
            true,
            crate::adjectives::AdjectiveSensitivity::Secret, false,
        )
        .unwrap_err();
    match err {
        LocusKitError::DrawerNotFound { .. } => {}
        other => panic!("expected DrawerNotFound, got {:?}", other),
    }
}
