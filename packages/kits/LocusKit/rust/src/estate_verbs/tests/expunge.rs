// codechi:test zit
use super::support::*;

// -----------------------------------------------------------------
// Expunge verb wrapper (cookbook §10.5)
// -----------------------------------------------------------------

#[test]
fn estate_expunge_requires_confirmation() {
    let estate = make_estate();
    let d = basic_capture(&estate, "to be expunged", "office");
    let err = estate.expunge(&d.id, "", false, 0, true, crate::adjectives::AdjectiveSensitivity::Secret, false).unwrap_err();
    assert!(
        matches!(err, LocusKitError::InvalidContent(_)),
        "expected InvalidContent for confirmation=false, got {:?}",
        err
    );
    // State unchanged.
    let after = estate.store.get_drawer(&d.id).unwrap().unwrap();
    assert_eq!(after.adjective_bitmap & 0x3F, State::Active.raw_value());
    assert_eq!(after.adjective_bitmap & (1 << 26), 0);
}

#[test]
fn estate_expunge_forwards_through_to_store_with_confirmation() {
    let estate = make_estate();
    let d = basic_capture(&estate, "to be expunged", "office");
    estate.expunge(&d.id, "operator request", true, 0, true, crate::adjectives::AdjectiveSensitivity::Secret, false).unwrap();
    let after = estate.store.get_drawer(&d.id).unwrap().unwrap();
    assert_eq!(after.adjective_bitmap & 0x3F, State::Tombstoned.raw_value());
    assert_ne!(
        after.adjective_bitmap & (1 << 26),
        0,
        "dreaming_recalc_required must be set on tombstone via expunge"
    );
    assert_eq!(after.content, "");
    assert!(after.tombstoned_at.is_some());
}

#[test]
fn estate_expunge_rejects_absent_row() {
    let estate = make_estate();
    let err = estate
        .expunge("cccccccc-cccc-4ccc-8ccc-cccccccccccc", "", true, 0, true, crate::adjectives::AdjectiveSensitivity::Secret, false)
        .unwrap_err();
    match err {
        LocusKitError::DrawerNotFound { .. } => {}
        other => panic!("expected DrawerNotFound, got {:?}", other),
    }
}
