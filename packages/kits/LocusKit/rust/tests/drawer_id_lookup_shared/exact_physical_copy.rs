// codechi:test rit

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::tunnel_operational::TunnelKind;
use persistence_kit::types::TypedValue;

use super::support::{NOW, VECTOR_LOWER, VECTOR_UPPER, each_backend, lookup, plant_with, plant, tunnel, rows, record, tid, strings, sorted};


#[test]
fn outline_ancestor_prefers_exact_endpoint_spelling() {
    each_backend("outline_ancestor_prefers_exact_endpoint_spelling", |backend| {
        let h = lookup(backend);
        let parent_upper = tid("outline-parent-of-upper");
        let parent_lower = tid("outline-parent-of-lower");
        let edge_upper = tid("outline-edge-upper");
        h.store.add_tunnel(&tunnel(&edge_upper, Some(VECTOR_UPPER), Some(parent_upper.as_str()), TunnelKind::Parent, 10, Some(1.0)))
            .expect("add parent edge");
        let mut edge = record(&h, "tunnels", &edge_upper);
        edge.insert("id".to_string(), TypedValue::Text(tid("outline-edge-lower")));
        edge.insert("sourceDrawerId".to_string(), TypedValue::Text(VECTOR_LOWER.to_string()));
        edge.insert("targetDrawerId".to_string(), TypedValue::Text(parent_lower.clone()));
        h.storage.row_store().insert("tunnels", edge).expect("plant lowercase parent edge");
        let from_lower = h.store.outline_ancestors(VECTOR_LOWER).unwrap_or_default();
        assert_eq!(from_lower, vec![parent_lower], "{backend:?}: the lowercase source's own parent is the ancestor");
        let from_upper = h.store.outline_ancestors(VECTOR_UPPER).unwrap_or_default();
        assert_eq!(from_upper, vec![parent_upper], "{backend:?}: the uppercase source's own parent is the ancestor");
    });
}

#[test]
fn expunge_scrubs_other_uuid_copy_with_guards() {
    each_backend("expunge_scrubs_other_uuid_copy_with_guards", |backend| {
        let h = lookup(backend);
        plant(&h, VECTOR_LOWER);
        plant(&h, VECTOR_UPPER);
        let audit_before = h.store.audit_events_for_row(VECTOR_LOWER).map(|e| e.len()).unwrap_or(0);
        let outcome = h.store.expunge_gated(VECTOR_LOWER, "test", None, NOW + 300_000, true, AdjectiveSensitivity::Secret, false);
        let scrubbed = outcome.as_ref().map(|o| {
            let mut ids = o.scrubbed_ids.clone();
            ids.sort();
            ids
        }).unwrap_or_default();
        assert_eq!(scrubbed, sorted(&[VECTOR_LOWER, VECTOR_UPPER]),
                   "{backend:?}: the expunge scrubs both physical copies it can reach");
        for row in rows(&h, "drawers", "id", &[VECTOR_LOWER, VECTOR_UPPER]) {
            assert_eq!(row.get("content"), Some(&TypedValue::Text(String::new())),
                       "{backend:?}: every scrubbed copy has its content emptied");
        }
        let audit_after = h.store.audit_events_for_row(VECTOR_LOWER).map(|e| e.len()).unwrap_or(0);
        assert_eq!(audit_after, audit_before + 2, "{backend:?}: each scrubbed copy has its audit event");

        let h = lookup(backend);
        plant(&h, VECTOR_LOWER);
        plant_with(&h, VECTOR_UPPER, "upper body", AdjectiveSensitivity::Restricted, "001", None);
        let upper_before = rows(&h, "drawers", "id", &[VECTOR_UPPER]);
        let audit_before = h.store.audit_events_for_row(VECTOR_LOWER).map(|e| e.len()).unwrap_or(0);
        let outcome = h.store.expunge_gated(VECTOR_LOWER, "test", None, NOW + 300_000, true, AdjectiveSensitivity::Elevated, false);
        let (skipped, scrubbed) = outcome
            .as_ref()
            .map(|o| (o.skipped_above_unlock, o.scrubbed_ids.clone()))
            .unwrap_or((usize::MAX, Vec::new()));
        assert_eq!(skipped, 1, "{backend:?}: the copy above the unlock is skipped and counted");
        assert_eq!(scrubbed, strings(&[VECTOR_LOWER]), "{backend:?}: only the copy within the unlock is scrubbed");
        assert_eq!(rows(&h, "drawers", "id", &[VECTOR_UPPER]), upper_before,
                   "{backend:?}: the copy above the unlock is byte-identical");
        let audit_after = h.store.audit_events_for_row(VECTOR_LOWER).map(|e| e.len()).unwrap_or(0);
        assert_eq!(audit_after, audit_before + 1, "{backend:?}: only the scrubbed copy is on the audit trail");

        let h = lookup(backend);
        plant(&h, VECTOR_LOWER);
        plant(&h, VECTOR_UPPER);
        let outcome = h.store.expunge_gated(VECTOR_UPPER, "test", None, NOW + 300_000, true, AdjectiveSensitivity::Secret, false);
        assert!(outcome.is_ok(), "{backend:?}: the expunge succeeds: {outcome:?}");
        let scrubbed = outcome.as_ref().map(|o| {
            let mut ids = o.scrubbed_ids.clone();
            ids.sort();
            ids
        }).unwrap_or_default();
        assert_eq!(scrubbed, sorted(&[VECTOR_LOWER, VECTOR_UPPER]),
                   "{backend:?}: the uppercase head walks and scrubs the lowercase copy too");
        for row in rows(&h, "drawers", "id", &[VECTOR_LOWER, VECTOR_UPPER]) {
            assert_eq!(row.get("content"), Some(&TypedValue::Text(String::new())),
                       "{backend:?}: every scrubbed copy has its content emptied");
        }
        let ledger: Vec<_> = rows(&h, "erasure_ledger", "drawer_id", &[VECTOR_LOWER, VECTOR_UPPER])
            .into_iter()
            .map(|row| row.get("drawer_id").cloned())
            .collect();
        assert_eq!(ledger, vec![Some(TypedValue::Text(VECTOR_UPPER.to_string()))],
                   "{backend:?}: the walked lowercase copy adds no second ledger row");
    });
}
