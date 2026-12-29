// codechi:test rit
//! The audited insert: commit, second parent, duplicate and case-equivalent ids.

use locus_kit::error::LocusKitError;
use locus_kit::tunnel::Tunnel;
use locus_kit::tunnel_operational::TunnelKind;
use uuid::Uuid;
use super::support::{NOW, BACKENDS, open, tunnel, tunnel_row, audit_of, audit_total};

/// An insert through the audited verb commits its row and its one capture event.
#[test]
fn insert_and_audit_commit_together() {
    for backend in BACKENDS {
        let open = open(backend);
        let stored = open
            .store
            .add_tunnel_audited(&tunnel("ins-commit"), "filer-a", NOW + 1)
            .unwrap_or_else(|e| panic!("{backend:?}: insert refused: {e:?}"));
        assert_eq!(stored.id, "ins-commit", "{backend:?}: returns the stored tunnel");
        assert!(open.store.get_tunnel("ins-commit").unwrap().is_some(), "{backend:?}: the row is committed");
        let events = audit_of(open.store.as_ref(), "ins-commit");
        assert_eq!(events.len(), 1, "{backend:?}: one event");
        assert_eq!(events[0].verb, "capture", "{backend:?}: an insert is a capture");
    }
}

/// A second parent for one child drawer is refused as InvalidContent by the
/// transaction-local parent check, with no row and no event, on both backends.
#[test]
fn parent_second_parent_refused() {
    for backend in BACKENDS {
        let open = open(backend);
        let child = Uuid::new_v4().to_string();
        let mut first = tunnel("parent-first");
        first.kind = TunnelKind::Parent;
        first.source_drawer_id = Some(child.clone());
        open.store.add_tunnel(&first).unwrap();

        let mut second = tunnel("parent-second");
        second.kind = TunnelKind::Parent;
        second.source_drawer_id = Some(child);
        match open.store.add_tunnel_audited(&second, "filer-a", NOW + 1) {
            Err(LocusKitError::InvalidContent(_)) => {}
            other => panic!("{backend:?}: a second parent is refused as InvalidContent, got {other:?}"),
        }
        assert!(open.store.get_tunnel("parent-second").unwrap().is_none(), "{backend:?}: no row");
        assert!(audit_of(open.store.as_ref(), "parent-second").is_empty(), "{backend:?}: no event");
    }
}

/// The second insert of an id is refused as InvalidContent, whatever its other fields,
/// with the row and the event log unchanged.
#[test]
fn duplicate_insert() {
    for backend in BACKENDS {
        let open = open(backend);
        open.store.add_tunnel_audited(&tunnel("dup"), "filer-a", NOW + 1).unwrap();
        let row = tunnel_row(open.store.as_ref(), "dup");
        let total = audit_total(open.store.as_ref());

        let mut again = tunnel("dup");
        again.label = "a different label".to_string();
        match open.store.add_tunnel_audited(&again, "filer-b", NOW + 2) {
            Err(LocusKitError::InvalidContent(_)) => {}
            other => panic!("{backend:?}: a duplicate is refused as InvalidContent, got {other:?}"),
        }
        assert_eq!(tunnel_row(open.store.as_ref(), "dup"), row, "{backend:?}: the row is unchanged");
        assert_eq!(audit_total(open.store.as_ref()), total, "{backend:?}: no event for the duplicate");
    }
}

/// Two spellings of one UUID are one tunnel: an insert under the other letter case is
/// a duplicate, and an unretire under it finds the stored row.
#[test]
fn case_equivalent_identity() {
    for backend in BACKENDS {
        let open = open(backend);
        let lower = Uuid::new_v4().to_string();
        let upper = lower.to_uppercase();
        open.store.add_tunnel_audited(&tunnel(&lower), "filer-a", NOW + 1).unwrap();

        match open.store.add_tunnel_audited(&tunnel(&upper), "filer-b", NOW + 2) {
            Err(LocusKitError::InvalidContent(_)) => {}
            other => panic!("{backend:?}: the upper-case duplicate is InvalidContent, got {other:?}"),
        }
        assert_eq!(audit_of(open.store.as_ref(), &lower).len(), 1, "{backend:?}: no second event");

        open.store.retire_tunnel(&lower, "omega", NOW + 3).unwrap();
        let restored = open
            .store
            .unretire_tunnel_audited(&upper, "reviewer", NOW + 4)
            .unwrap_or_else(|e| panic!("{backend:?}: unretire by the other spelling refused: {e:?}"));
        assert_eq!(restored.id, lower, "{backend:?}: the stored spelling is returned");
        assert_eq!(restored.operational_bitmap & Tunnel::IS_RETIRED_BIT, 0, "{backend:?}: bit 13 cleared");
    }
}
