use crate::error::LocusKitError;
use crate::estate::Estate;
use crate::frames::AssociateFrame;
use uuid::Uuid;

impl Estate {
    // MARK: - associate

    /// Create an association between two rows in the estate.
    ///
    /// Validates both endpoints, looks up both drawers, derives `lattice_anchor`
    /// from endpoint A (the source), sets state to `.active` (associations are born
    /// active, adjective_bitmap = 0), and calls `DrawerStore::add_association`.
    /// Per cookbook §10.8.
    ///
    /// - `frame.a` and `frame.b` must be non-empty (`LocusKitError::InvalidContent`
    ///   otherwise) and must identify existing drawers (`LocusKitError::DrawerNotFound`
    ///   on any missing endpoint).
    /// - `now` is epoch milliseconds.
    pub fn associate(
        &self,
        frame: AssociateFrame,
        now: i64,
    ) -> Result<crate::association::Association, LocusKitError> {
        if frame.a.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "associate endpoint a must not be empty".to_string(),
            ));
        }
        if frame.b.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "associate endpoint b must not be empty".to_string(),
            ));
        }
        let drawer_a = self
            .store
            .get_drawer(&frame.a)?
            .ok_or_else(|| LocusKitError::DrawerNotFound { id: frame.a.clone() })?;
        let drawer_b = self
            .store
            .get_drawer(&frame.b)?
            .ok_or_else(|| LocusKitError::DrawerNotFound { id: frame.b.clone() })?;

        // Resolve wing/room names from the node tree for each drawer's
        // parent_node_id, which is a room or a chest under one (ADR-026).
        // Falls back to empty strings if node_store is unavailable.
        let resolve_names = |parent_node_id: &str| -> (String, String) {
            if let Some(ref ns) = self.node_store {
                let parent_uuid = Uuid::parse_str(parent_node_id).ok();
                let room_node = parent_uuid.and_then(|u| ns.room_node_for_parent(u).ok().flatten());
                let room_name = room_node
                    .as_ref()
                    .map(|n| n.display_name.clone())
                    .unwrap_or_default();
                let wing_node = room_node
                    .and_then(|n| n.parent_id)
                    .and_then(|pid| ns.get_node(pid).ok().flatten());
                let wing_name = wing_node
                    .map(|n| n.display_name)
                    .unwrap_or_default();
                (wing_name, room_name)
            } else {
                (String::new(), String::new())
            }
        };

        let (source_wing, source_room) = resolve_names(&drawer_a.parent_node_id);
        let (target_wing, target_room) = resolve_names(&drawer_b.parent_node_id);

        // Association label derives from endpoint A's room and endpoint B's room.
        let label = format!("{}→{}", source_room, target_room);

        // Adjective bitmap: state .active is the zero baseline (raw 0),
        // so adjective_bitmap = 0. Associations are born active, not pending.

        // Lattice anchor derives from endpoint A (the source drawer).
        let lattice_anchor = crate::estate_types::LatticeAnchor {
            udc_code: drawer_a.udc_code.clone(),
            udc_facets: drawer_a.udc_facets.clone(),
            wikidata_qid: drawer_a.wikidata_qid.clone(),
            wikidata_qids_secondary: drawer_a.wikidata_qids_secondary.clone(),
        };

        let association = crate::association::Association {
            id: Uuid::new_v4().to_string(),
            source_wing,
            source_room,
            source_drawer_id: Some(drawer_a.id.clone()),
            target_wing,
            target_room,
            target_drawer_id: Some(drawer_b.id.clone()),
            label,
            lattice_anchor,
            adjective_bitmap: 0, // .active is raw 0
            operational_bitmap: 0,
            provenance_bitmap: 0,
            added_by: "associate".to_string(),
            filed_at: now,
            tombstoned_at: None,
            removed_by_batch: None,
        };
        self.store.add_association(&association)?;
        Ok(association)
    }
}
