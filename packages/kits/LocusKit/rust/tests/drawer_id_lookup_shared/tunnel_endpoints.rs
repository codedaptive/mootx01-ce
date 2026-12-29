// codechi:test zit
//! Tunnel endpoint reads, batch reads and touching reads across spellings.

use locus_kit::tunnel::TunnelReadDirection;
use locus_kit::tunnel_operational::TunnelKind;

use super::support::{VECTOR_LOWER, VECTOR_UPPER, SECOND_LOWER, SECOND_UPPER, each_backend, lookup, tunnel, tid, strings, tunnel_ids};

// MARK: - 4. Tunnel endpoints

/// Single-drawer tunnel reads find endpoints stored in the other spelling, keep the stored
/// endpoint text, and return tunnels in filedAt order.
#[test]
fn tunnel_endpoint_reads_match_other_spelling() {
    each_backend("tunnel_endpoint_reads_match_other_spelling", |backend| {
        let h = lookup(backend);
        let first = tid("endpoint-first");
        let second = tid("endpoint-second");
        h.store.add_tunnel(&tunnel(&first, Some(VECTOR_LOWER), Some(SECOND_UPPER), TunnelKind::References, 10, None))
            .expect("add tunnel");
        h.store.add_tunnel(&tunnel(&second, Some(VECTOR_LOWER), Some(SECOND_LOWER), TunnelKind::References, 20, None))
            .expect("add tunnel");
        // activeTunnelsFrom(drawerId:) is the source-list read in Rust.
        let from = h.store.active_tunnels_from_sources(&strings(&[VECTOR_UPPER])).unwrap_or_default();
        assert_eq!(tunnel_ids(&from), vec![first.clone(), second.clone()],
                   "{backend:?}: the upper source finds both lowercase-stored tunnels");
        assert_eq!(from.first().and_then(|t| t.source_drawer_id.as_deref()), Some(VECTOR_LOWER),
                   "{backend:?}: the source endpoint is returned as stored");
        // activeTunnelsTo(drawerId:) is the incoming touching read in Rust.
        let to = h.store
            .active_tunnels_touching(&[TunnelKind::References], &strings(&[SECOND_LOWER]), TunnelReadDirection::Incoming)
            .unwrap_or_default();
        assert_eq!(tunnel_ids(&to), vec![first, second],
                   "{backend:?}: the lower target finds the uppercase-stored tunnel too");
        assert_eq!(to.first().and_then(|t| t.target_drawer_id.as_deref()), Some(SECOND_UPPER),
                   "{backend:?}: the target endpoint is returned as stored");
    });
}

/// Batch tunnel reads keep each tunnel once, under either caller spelling, and order them by filedAt.
#[test]
fn tunnel_batch_reads_group_by_caller_spelling() {
    each_backend("tunnel_batch_reads_group_by_caller_spelling", |backend| {
        let h = lookup(backend);
        let first = tid("batch-first");
        let second = tid("batch-second");
        let third = tid("batch-third");
        h.store.add_tunnel(&tunnel(&first, Some(VECTOR_LOWER), Some(SECOND_UPPER), TunnelKind::References, 10, None))
            .expect("add tunnel");
        h.store.add_tunnel(&tunnel(&second, Some(VECTOR_LOWER), Some(SECOND_UPPER), TunnelKind::References, 20, None))
            .expect("add tunnel");
        h.store.add_tunnel(&tunnel(&third, Some(SECOND_UPPER), Some(VECTOR_UPPER), TunnelKind::References, 30, None))
            .expect("add tunnel");
        // Rust returns one list in filedAt order, not Swift's map keyed by the caller's spelling.
        let grouped = h.store.active_tunnels_from_sources(&strings(&[VECTOR_UPPER, SECOND_LOWER])).unwrap_or_default();
        assert_eq!(tunnel_ids(&grouped), vec![first.clone(), second.clone(), third],
                   "{backend:?}: each tunnel of either caller spelling appears once, in filedAt order");
        let both = h.store.active_tunnels_from_sources(&strings(&[VECTOR_UPPER, VECTOR_LOWER])).unwrap_or_default();
        assert_eq!(tunnel_ids(&both), vec![first, second],
                   "{backend:?}: a tunnel read under both spellings appears once");
    });
}

/// Active-touching reads find lowercase UUID and non-UUID endpoints through uppercase
/// caller probes (B-11b's extra non-UUID case folding).
#[test]
fn active_touching_keeps_case_folding() {
    each_backend("active_touching_keeps_case_folding", |backend| {
        let h = lookup(backend);
        let uuid_tunnel = tid("touch-uuid");
        let room_tunnel = tid("touch-room");
        h.store.add_tunnel(&tunnel(&uuid_tunnel, Some(VECTOR_LOWER), Some(SECOND_UPPER), TunnelKind::References, 10, None))
            .expect("add tunnel");
        h.store.add_tunnel(&tunnel(&room_tunnel, Some(VECTOR_UPPER), Some("room-a"), TunnelKind::References, 20, None))
            .expect("add tunnel");
        let touching = h.store
            .active_tunnels_touching(&[TunnelKind::References], &strings(&[VECTOR_UPPER]), TunnelReadDirection::Outgoing)
            .unwrap_or_default();
        assert_eq!(tunnel_ids(&touching), vec![uuid_tunnel, room_tunnel.clone()],
                   "{backend:?}: the uppercase probe finds both sources");
        let room = h.store
            .active_tunnels_touching(&[TunnelKind::References], &strings(&["ROOM-A"]), TunnelReadDirection::Incoming)
            .unwrap_or_default();
        assert_eq!(tunnel_ids(&room), vec![room_tunnel],
                   "{backend:?}: the non-UUID probe folds case (B-11b)");
    });
}
