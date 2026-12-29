// codechi:test zit
//! Outline reads and reparenting across spellings.

use locus_kit::tunnel::Tunnel;
use locus_kit::tunnel_operational::TunnelKind;

use super::support::{NOW, VECTOR_LOWER, VECTOR_UPPER, SECOND_LOWER, SECOND_UPPER, each_backend, lookup, tunnel, tid, strings};

// MARK: - 5. Outline

/// Outline children and ancestors found by a drawer's other spelling return stored endpoints.
#[test]
fn outline_reads_match_other_spelling() {
    each_backend("outline_reads_match_other_spelling", |backend| {
        let h = lookup(backend);
        h.store.add_tunnel(&tunnel(&tid("outline-edge"), Some(VECTOR_UPPER), Some(SECOND_LOWER), TunnelKind::Parent, 10, Some(1.0)))
            .expect("add parent edge");
        let children = h.store.outline_children(SECOND_UPPER).unwrap_or_default();
        let sources: Vec<Option<String>> = children.iter().map(|t| t.source_drawer_id.clone()).collect();
        assert_eq!(sources, vec![Some(VECTOR_UPPER.to_string())],
                   "{backend:?}: the upper parent finds its lowercase-stored parent edge");
        let ancestors = h.store.outline_ancestors(VECTOR_LOWER).unwrap_or_default();
        assert_eq!(ancestors, strings(&[SECOND_LOWER]), "{backend:?}: the lower child walks up to the stored parent");
    });
}

/// Reparenting under the other spelling tombstones the existing parent edge, so the child keeps one
/// active parent.
#[test]
fn reparent_keeps_one_active_parent_across_spellings() {
    each_backend("reparent_keeps_one_active_parent_across_spellings", |backend| {
        let h = lookup(backend);
        let old_parent = tid("parent-old");
        let new_parent = tid("parent-new");
        h.store.add_tunnel(&tunnel(&tid("edge-old"), Some(VECTOR_UPPER), Some(old_parent.as_str()), TunnelKind::Parent, 10, Some(1.0)))
            .expect("add parent edge");
        let moved = h.store.reparent_drawer(VECTOR_LOWER, Some(new_parent.as_str()), 2.0, "Wing", "Room", "test", NOW + 100_000);
        assert!(moved.is_ok(), "{backend:?}: the reparent under the other spelling succeeds");
        let old_children = h.store.outline_children(&old_parent).unwrap_or_default();
        assert!(old_children.is_empty(), "{backend:?}: the old parent edge is tombstoned");
        let parents: Vec<Tunnel> = h.store
            .active_tunnels_from_sources(&strings(&[VECTOR_UPPER, VECTOR_LOWER]))
            .unwrap_or_default()
            .into_iter()
            .filter(|t| matches!(t.kind, TunnelKind::Parent))
            .collect();
        assert_eq!(parents.len(), 1, "{backend:?}: the child holds one active parent edge in either spelling");
    });
}
