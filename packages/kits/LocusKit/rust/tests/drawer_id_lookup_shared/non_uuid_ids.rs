// codechi:test zit
//! Non-UUID ids stay byte-exact.

use locus_kit::id_binding::texts_id_spellings;
use locus_kit::tunnel::TunnelReadDirection;
use locus_kit::tunnel_operational::TunnelKind;

use super::support::{VECTOR_UPPER, Backend, each_backend, lookup, tunnel, tid, strings, tunnel_ids};

// MARK: - 12. Non-UUID ids stay byte-exact

/// A non-UUID id matches only its exact text: case-distinct text is not the same id.
#[test]
fn non_uuid_ids_remain_byte_exact() {
    each_backend("non_uuid_ids_remain_byte_exact", |backend| {
        let h = lookup(backend);
        let id = tid("room-byte-exact");
        h.store.add_tunnel(&tunnel(&id, Some("Room-A"), Some(VECTOR_UPPER), TunnelKind::References, 10, None))
            .expect("add tunnel");
        assert!(h.store.active_tunnels_from_sources(&strings(&["room-a"])).unwrap_or_default().is_empty(),
                "{backend:?}: the lowercase spelling of a non-UUID id does not match");
        let exact = h.store.active_tunnels_from_sources(&strings(&["Room-A"])).unwrap_or_default();
        assert_eq!(tunnel_ids(&exact), vec![id], "{backend:?}: the exact non-UUID text matches");
    });
}

/// The shared multi-spelling union keeps two canonically equivalent texts that differ in their
/// UTF-8 bytes. Rust's String equality is byte equality, so the union keeps both.
#[test]
fn non_uuid_union_keeps_utf8_distinct_spellings() {
    let composed = "caf\u{E9}";
    let decomposed = "cafe\u{301}";
    let union = texts_id_spellings(&[composed, decomposed]);
    assert_eq!(union, strings(&[composed, decomposed]),
               "two UTF-8-distinct non-UUID ids are both kept, in first-seen order");
}

/// An active-touching probe that carries both UTF-8 spellings of one non-UUID id reaches the
/// tunnel stored under the decomposed spelling. This gate runs on SQLite only, whose text
/// comparison is byte-exact; it does not test InMemory's comparison.
#[test]
fn non_uuid_touching_probe_keeps_utf8_distinct_spellings() {
    let composed = "caf\u{E9}";
    let decomposed = "cafe\u{301}";
    let h = lookup(Backend::Sqlite);
    let id = tid("decomposed-touch");
    h.store.add_tunnel(&tunnel(&id, Some(decomposed), Some(VECTOR_UPPER), TunnelKind::References, 10, None))
        .expect("add tunnel");
    let found = h.store
        .active_tunnels_touching(&[TunnelKind::References], &strings(&[composed, decomposed]), TunnelReadDirection::Outgoing)
        .unwrap_or_default();
    assert_eq!(tunnel_ids(&found), vec![id],
               "the decomposed spelling is probed and found, not merged into the composed one");
}
