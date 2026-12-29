// codechi:test rit
//! Mixed-case and ambiguous UUID identities.

use locus_kit::error::LocusKitError;
use locus_kit::tunnel::Tunnel;
use locus_kit::tunnel_operational::TunnelKind;
use uuid::Uuid;
use super::support::{NOW, BACKENDS, open, tunnel, retired_on_insert, parent_of, tunnel_row, audit_of, audit_total};

/// A mixed-case UUID is one identity in its stored spelling: the lower and upper
/// spellings of it are duplicates, and an unretire by the canonical (lower-case)
/// spelling finds the row and returns the stored spelling. A non-UUID id is
/// case-sensitive, so two spellings of it are two tunnels. A child drawer in one
/// UUID spelling is the same child in the other.
#[test]
fn mixed_case_uuid_identity() {
    let mixed = "0a1B2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d";
    let lower = mixed.to_lowercase();
    let upper = mixed.to_uppercase();
    for backend in BACKENDS {
        let open = open(backend);
        let stored = open
            .store
            .add_tunnel_audited(&tunnel(mixed), "filer-a", NOW + 1)
            .unwrap_or_else(|e| panic!("{backend:?}: mixed-case insert refused: {e:?}"));
        assert_eq!(stored.id, mixed, "{backend:?}: the stored spelling is kept");

        for spelling in [&lower, &upper] {
            match open.store.add_tunnel_audited(&tunnel(spelling), "filer-b", NOW + 2) {
                Err(LocusKitError::InvalidContent(_)) => {}
                other => panic!("{backend:?}: {spelling} is a duplicate, got {other:?}"),
            }
        }
        assert_eq!(audit_of(open.store.as_ref(), mixed).len(), 1, "{backend:?}: no event for a duplicate");

        open.store.retire_tunnel(mixed, "omega", NOW + 3).unwrap();
        let restored = open
            .store
            .unretire_tunnel_audited(&lower, "reviewer", NOW + 4)
            .unwrap_or_else(|e| panic!("{backend:?}: unretire by the canonical spelling refused: {e:?}"));
        assert_eq!(restored.id, mixed, "{backend:?}: the stored spelling is returned");
        assert_eq!(restored.operational_bitmap & Tunnel::IS_RETIRED_BIT, 0, "{backend:?}: bit 13 cleared");

        open.store.add_tunnel_audited(&tunnel("Mixed-Case-Tunnel"), "filer-a", NOW + 5).unwrap();
        open.store.add_tunnel_audited(&tunnel("mixed-case-tunnel"), "filer-a", NOW + 6).unwrap();
        assert!(open.store.get_tunnel("Mixed-Case-Tunnel").unwrap().is_some(), "{backend:?}: distinct non-UUID id");
        assert!(open.store.get_tunnel("mixed-case-tunnel").unwrap().is_some(), "{backend:?}: distinct non-UUID id");

        open.store.add_tunnel_audited(&parent_of("parent-mixed-first", mixed), "filer-a", NOW + 7).unwrap();
        match open.store.add_tunnel_audited(&parent_of("parent-mixed-second", &lower), "filer-a", NOW + 8) {
            Err(LocusKitError::InvalidContent(_)) => {}
            other => panic!("{backend:?}: the same child in the other UUID spelling has a parent, got {other:?}"),
        }
        open.store.add_tunnel_audited(&parent_of("parent-case-a", "Child-A"), "filer-a", NOW + 9).unwrap();
        open.store.add_tunnel_audited(&parent_of("parent-case-b", "child-a"), "filer-a", NOW + 10).unwrap();
    }
}

/// Two live rows whose ids are one UUID in different letter cases are an ambiguous
/// identity. Unretire by either spelling and a duplicate insert are refused as
/// InvalidContent without changing those rows or their audit log; no first row is picked.
/// A separate parent insert is refused when its child UUID already has a parent under
/// another case spelling. The existing rows are seeded through raw, unaudited insertion.
#[test]
fn ambiguous_uuid_identity() {
    for backend in BACKENDS {
        let open = open(backend);
        let base = Uuid::new_v4().to_string();
        let lower = base.to_lowercase();
        let upper = base.to_uppercase();
        open.store.add_tunnel(&retired_on_insert(&lower)).unwrap();
        open.store.add_tunnel(&retired_on_insert(&upper)).unwrap();
        let lower_row = tunnel_row(open.store.as_ref(), &lower);
        let upper_row = tunnel_row(open.store.as_ref(), &upper);
        let total = audit_total(open.store.as_ref());

        for spelling in [&lower, &upper] {
            match open.store.unretire_tunnel_audited(spelling, "reviewer", NOW + 1) {
                Err(LocusKitError::InvalidContent(detail)) => assert_eq!(
                    detail, format!("Tunnel id {spelling} matches 2 live rows"), "{backend:?}"
                ),
                other => panic!("{backend:?}: an ambiguous unretire of {spelling} is InvalidContent, got {other:?}"),
            }
        }
        match open.store.add_tunnel_audited(&tunnel(&upper), "filer-a", NOW + 2) {
            Err(LocusKitError::InvalidContent(_)) => {}
            other => panic!("{backend:?}: a duplicate of an ambiguous identity is InvalidContent, got {other:?}"),
        }
        assert_eq!(tunnel_row(open.store.as_ref(), &lower), lower_row, "{backend:?}: lower row unchanged");
        assert_eq!(tunnel_row(open.store.as_ref(), &upper), upper_row, "{backend:?}: upper row unchanged");
        assert_eq!(audit_total(open.store.as_ref()), total, "{backend:?}: no event for any refusal");

        // A parent insert whose child matches a genuine parent in another letter case is refused.
        let child = Uuid::new_v4().to_string();
        let mut seeded_parent = tunnel("raw-parent");
        seeded_parent.kind = TunnelKind::Parent;
        seeded_parent.source_drawer_id = Some(child.to_lowercase());
        open.store.add_tunnel(&seeded_parent).unwrap();
        match open.store.add_tunnel_audited(&parent_of("parent-other-case", &child.to_uppercase()), "filer-a", NOW + 3) {
            Err(LocusKitError::InvalidContent(_)) => {}
            other => panic!("{backend:?}: a parent of a genuine child in another case is refused, got {other:?}"),
        }
        assert!(open.store.get_tunnel("parent-other-case").unwrap().is_none(), "{backend:?}: no parent row written");
    }
}
