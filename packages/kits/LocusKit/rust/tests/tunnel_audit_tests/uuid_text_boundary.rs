// codechi:test zit
//! Tunnel identity is the complete UTF-8 text, never a prefix.

use locus_kit::error::LocusKitError;
use locus_kit::tunnel::Tunnel;
use uuid::Uuid;
use super::support::{NOW, BACKENDS, open, tunnel, retired_on_insert, parent_of, tunnel_row, audit_total};

/// Tunnel identity uses complete UTF-8 text, folding UUID letter case, never a prefix.
/// A stored UUID followed by a NUL and a tail is a different tunnel: the bare UUID's
/// unretire is TunnelNotFound and leaves that row alone, a distinct UUID inserts, and
/// the exact NUL id unretires. A false candidate stored first does not hide a real
/// mixed-case UUID from duplicate checks or unretire. A separate parent check refuses
/// a second parent for the same child UUID in another case; the false row stays untouched.
#[test]
fn uuid_text_identity_boundary() {
    for backend in BACKENDS {
        // An absent UUID whose text is the prefix of a stored id with a NUL and a tail.
        {
        let open = open(backend);
        let absent = Uuid::new_v4().to_string();
        let suffixed = format!("{absent}\u{0}tail");
        open.store
            .add_tunnel_audited(&retired_on_insert(&suffixed), "filer-a", NOW + 1)
            .unwrap_or_else(|e| panic!("{backend:?}: suffixed id refused: {e:?}"));
        let suffixed_row = tunnel_row(open.store.as_ref(), &suffixed);
        let total = audit_total(open.store.as_ref());

        match open.store.unretire_tunnel_audited(&absent, "reviewer", NOW + 2) {
            Err(LocusKitError::TunnelNotFound { id }) => assert_eq!(id, absent, "{backend:?}: the absent id"),
            other => panic!("{backend:?}: the absent UUID is TunnelNotFound, got {other:?}"),
        }
        assert_eq!(tunnel_row(open.store.as_ref(), &suffixed), suffixed_row, "{backend:?}: suffix row untouched");
        assert_eq!(audit_total(open.store.as_ref()), total, "{backend:?}: no event for the absent unretire");

        let distinct = Uuid::new_v4().to_string();
        open.store
            .add_tunnel_audited(&tunnel(&distinct), "filer-a", NOW + 3)
            .unwrap_or_else(|e| panic!("{backend:?}: a distinct UUID refused: {e:?}"));

        let restored = open
            .store
            .unretire_tunnel_audited(&suffixed, "reviewer", NOW + 4)
            .unwrap_or_else(|e| panic!("{backend:?}: the exact NUL id refused: {e:?}"));
        assert_eq!(restored.id, suffixed, "{backend:?}: the exact id is returned");
        assert_eq!(restored.operational_bitmap & Tunnel::IS_RETIRED_BIT, 0, "{backend:?}: exact id unretired");
        }

        // A false candidate stored first must not hide the real mixed-case UUID.
        let open = open(backend);
        let mixed = "0a1B2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d";
        let lower = mixed.to_lowercase();
        let upper = mixed.to_uppercase();
        let false_id = format!("{lower}\u{0}tail");
        open.store
            .add_tunnel_audited(&retired_on_insert(&false_id), "filer-a", NOW + 1)
            .unwrap_or_else(|e| panic!("{backend:?}: false candidate refused: {e:?}"));
        let false_row = tunnel_row(open.store.as_ref(), &false_id);
        open.store
            .add_tunnel_audited(&retired_on_insert(mixed), "filer-a", NOW + 2)
            .unwrap_or_else(|e| panic!("{backend:?}: real mixed UUID refused behind a false candidate: {e:?}"));

        for spelling in [&lower, &upper] {
            match open.store.add_tunnel_audited(&tunnel(spelling), "filer-b", NOW + 3) {
                Err(LocusKitError::InvalidContent(_)) => {}
                other => panic!("{backend:?}: {spelling} is a genuine duplicate, got {other:?}"),
            }
        }
        let restored = open
            .store
            .unretire_tunnel_audited(&lower, "reviewer", NOW + 4)
            .unwrap_or_else(|e| panic!("{backend:?}: canonical unretire refused: {e:?}"));
        assert_eq!(restored.id, mixed, "{backend:?}: the real row is found and its stored spelling returned");
        assert_eq!(restored.operational_bitmap & Tunnel::IS_RETIRED_BIT, 0, "{backend:?}: the real row unretired");

        open.store
            .add_tunnel_audited(&parent_of("p-real-first", mixed), "filer-a", NOW + 5)
            .unwrap_or_else(|e| panic!("{backend:?}: first parent refused: {e:?}"));
        match open.store.add_tunnel_audited(&parent_of("p-real-second", &lower), "filer-a", NOW + 6) {
            Err(LocusKitError::InvalidContent(_)) => {}
            other => panic!("{backend:?}: the real child's parent is found behind the false row, got {other:?}"),
        }
        assert_eq!(tunnel_row(open.store.as_ref(), &false_id), false_row, "{backend:?}: the false row is untouched");
    }
}
