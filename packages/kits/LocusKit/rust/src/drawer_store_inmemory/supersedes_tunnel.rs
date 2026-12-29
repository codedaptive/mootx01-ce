//! `DrawerStoreCore::supersedes_tunnel`.
use super::*;

impl DrawerStoreCore {
    /// The `supersedes` tunnel from successor `d` to its predecessor, with
    /// both ends' wing/room names resolved from the node tree through
    /// `row_store` (the shared store, or an open transaction's own rows).
    pub(super) fn supersedes_tunnel(
        row_store: &dyn RowStore,
        d: &Drawer,
        prior_id: &str,
    ) -> Result<Tunnel, LocusKitError> {
        let prior_rows = row_store
            .query(
                T_DRAWERS,
                Some(&text_id_eq(Column::new(T_DRAWERS, "id"), prior_id)),
                &[],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        let prior_row = preferred_row(&prior_rows, "id", prior_id).ok_or_else(|| LocusKitError::DrawerNotFound {
            id: prior_id.to_string(),
        })?;
        let prior_parent_node_id = string_value_of(prior_row.get("parent_node_id"));
        let node_names = Self::resolve_node_names_in(
            row_store,
            &[d.parent_node_id.clone(), prior_parent_node_id.clone()],
        )?;
        let source_names = node_names.get(&d.parent_node_id).cloned().unwrap_or_default();
        let prior_names = node_names.get(&prior_parent_node_id).cloned().unwrap_or_default();
        let mut tunnel = Tunnel::new(
            format!("supersedes:{}:{}", d.id, prior_id),
            source_names.0,
            source_names.1,
            prior_names.0,
            prior_names.1,
            "supersedes".to_string(),
            d.added_by.clone(),
            d.filed_at,
        );
        tunnel.kind = TunnelKind::Supersedes;
        tunnel.source_drawer_id = Some(d.id.clone());
        tunnel.target_drawer_id = Some(prior_id.to_string());
        Ok(tunnel)
    }
}
