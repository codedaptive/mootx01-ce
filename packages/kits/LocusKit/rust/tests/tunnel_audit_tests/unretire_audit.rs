// codechi:test rit
//! The audited unretire: commit, the already-clear no-op, missing and tombstoned ids.

use locus_kit::error::LocusKitError;
use locus_kit::tunnel::Tunnel;
use super::support::{NOW, BACKENDS, open, tunnel, tunnel_row, audit_of, audit_total, retired_tunnel};

/// An unretire commits the cleared bit 13 and one mutate event, which carries the
/// stored triple before and after with only bit 13 different.
#[test]
fn unretire_and_audit_commit_together() {
    for backend in BACKENDS {
        let open = open(backend);
        retired_tunnel(open.store.as_ref(), "unret");
        let retired = open.store.get_tunnel("unret").unwrap().unwrap();
        assert_ne!(retired.operational_bitmap & Tunnel::IS_RETIRED_BIT, 0, "{backend:?}: setup retired it");

        let restored = open
            .store
            .unretire_tunnel_audited("unret", "reviewer", NOW + 3)
            .unwrap_or_else(|e| panic!("{backend:?}: unretire refused: {e:?}"));
        let cleared = retired.operational_bitmap & !Tunnel::IS_RETIRED_BIT;
        assert_eq!(restored.operational_bitmap, cleared, "{backend:?}: returns the cleared row");
        assert_eq!(open.store.get_tunnel("unret").unwrap().unwrap().operational_bitmap, cleared, "{backend:?}: stored");

        let events = audit_of(open.store.as_ref(), "unret");
        let verbs: Vec<&str> = events.iter().map(|e| e.verb.as_str()).collect();
        assert_eq!(verbs, ["capture", "mutate"], "{backend:?}: the insert, then the unretire");
        let mutate = &events[1];
        assert_eq!(mutate.actor, "reviewer", "{backend:?}: the actor is the caller's");
        assert_eq!(mutate.hlc.physical_time, NOW + 3, "{backend:?}: the event clock is now");
        assert_eq!(mutate.before_operational, Some(retired.operational_bitmap), "{backend:?}: before is stored");
        assert_eq!(mutate.after_operational, cleared, "{backend:?}: after clears only bit 13");
        assert_eq!(mutate.before_adjective, Some(retired.adjective_bitmap), "{backend:?}: before adjective");
        assert_eq!(mutate.after_adjective, retired.adjective_bitmap, "{backend:?}: after adjective kept");
        assert_eq!(mutate.before_provenance, Some(retired.provenance_bitmap), "{backend:?}: before provenance");
        assert_eq!(mutate.after_provenance, retired.provenance_bitmap, "{backend:?}: after provenance kept");
    }
}

/// An unretire of a tunnel whose bit 13 is already clear returns it unchanged, with
/// no write and no event.
#[test]
fn already_clear_is_noop() {
    for backend in BACKENDS {
        let open = open(backend);
        open.store.add_tunnel_audited(&tunnel("clear"), "filer-a", NOW + 1).unwrap();
        let row = tunnel_row(open.store.as_ref(), "clear");
        let total = audit_total(open.store.as_ref());

        let returned = open
            .store
            .unretire_tunnel_audited("clear", "reviewer", NOW + 2)
            .unwrap_or_else(|e| panic!("{backend:?}: refused: {e:?}"));
        assert_eq!(returned.operational_bitmap & Tunnel::IS_RETIRED_BIT, 0, "{backend:?}: still clear");
        assert_eq!(tunnel_row(open.store.as_ref(), "clear"), row, "{backend:?}: no write");
        assert_eq!(audit_total(open.store.as_ref()), total, "{backend:?}: no event");
        assert_eq!(audit_of(open.store.as_ref(), "clear").len(), 1, "{backend:?}: only the insert");

        // After a successful unretire, a retry is the same no-op: no write and no event.
        open.store.retire_tunnel("clear", "omega", NOW + 3).unwrap();
        let cleared = open
            .store
            .unretire_tunnel_audited("clear", "reviewer", NOW + 4)
            .unwrap_or_else(|e| panic!("{backend:?}: unretire after retire refused: {e:?}"));
        let row = tunnel_row(open.store.as_ref(), "clear");
        let total = audit_total(open.store.as_ref());
        let retry = open
            .store
            .unretire_tunnel_audited("clear", "reviewer", NOW + 5)
            .unwrap_or_else(|e| panic!("{backend:?}: retry refused: {e:?}"));
        assert_eq!(retry.operational_bitmap, cleared.operational_bitmap, "{backend:?}: the retry returns the same row");
        assert_eq!(tunnel_row(open.store.as_ref(), "clear"), row, "{backend:?}: the retry writes nothing");
        assert_eq!(audit_total(open.store.as_ref()), total, "{backend:?}: the retry writes no event");
        assert_eq!(audit_of(open.store.as_ref(), "clear").len(), 2, "{backend:?}: the insert and the one unretire");
    }
}

/// An id that does not exist, and a tombstoned tunnel, are both TunnelNotFound, with
/// no write and no event.
#[test]
fn missing_and_tombstoned() {
    for backend in BACKENDS {
        let open = open(backend);
        match open.store.unretire_tunnel_audited("no-such-tunnel", "reviewer", NOW + 1) {
            Err(LocusKitError::TunnelNotFound { id }) => assert_eq!(id, "no-such-tunnel", "{backend:?}"),
            other => panic!("{backend:?}: a missing id is TunnelNotFound, got {other:?}"),
        }

        let mut gone = tunnel("tombstoned");
        gone.operational_bitmap = Tunnel::IS_RETIRED_BIT;
        gone.tombstoned_at = Some(NOW);
        open.store.add_tunnel(&gone).unwrap();
        let row = tunnel_row(open.store.as_ref(), "tombstoned");
        let total = audit_total(open.store.as_ref());

        match open.store.unretire_tunnel_audited("tombstoned", "reviewer", NOW + 2) {
            Err(LocusKitError::TunnelNotFound { id }) => assert_eq!(id, "tombstoned", "{backend:?}"),
            other => panic!("{backend:?}: a tombstoned tunnel is TunnelNotFound, got {other:?}"),
        }
        assert_eq!(tunnel_row(open.store.as_ref(), "tombstoned"), row, "{backend:?}: row unchanged");
        assert_eq!(audit_total(open.store.as_ref()), total, "{backend:?}: no event");
    }
}
