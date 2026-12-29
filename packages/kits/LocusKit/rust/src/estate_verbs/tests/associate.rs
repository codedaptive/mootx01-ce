// codechi:test zit
use super::support::*;

#[test]
fn associate_with_missing_endpoint_returns_drawer_not_found() {
    let estate = make_estate();
    let err = estate
        .associate(
            crate::frames::AssociateFrame::new("missing-a", "missing-b", 0.5),
            1_700_000_000,
        )
        .unwrap_err();
    assert!(matches!(err, LocusKitError::DrawerNotFound { .. }));
}

#[test]
fn associate_with_existing_endpoints_returns_association() {
    let estate = make_estate();
    let drawer_a = basic_capture(&estate, "endpoint-a", "room-a");
    let drawer_b = basic_capture(&estate, "endpoint-b", "room-b");
    let assoc = estate
        .associate(
            crate::frames::AssociateFrame::new(&drawer_a.id, &drawer_b.id, 0.7),
            1_700_000_000,
        )
        .expect("associate should succeed with existing endpoints");
    assert_eq!(assoc.source_drawer_id, Some(drawer_a.id.clone()));
    assert_eq!(assoc.target_drawer_id, Some(drawer_b.id.clone()));
    assert_eq!(assoc.added_by, "associate");
}
