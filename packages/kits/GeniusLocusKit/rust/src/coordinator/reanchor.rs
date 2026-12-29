//! `EstateCoordinator::reanchor_at`: Move a drawer's room and/or lattice anchor.

use super::*;

impl EstateCoordinator {
    // MARK: - reanchor

    /// Move a drawer's room and/or lattice anchor at the caller's instant
    /// `now` (epoch milliseconds). At least one of `to_room` / `to_lattice`
    /// must be present; an empty reanchor raises `VerbError::EmptyReanchor`
    /// at the boundary before dispatch.
    ///
    /// When this move changes room (`to_room` or `to_wing` supplied),
    /// the incremental anomaly sweep's source room, read before the move, is
    /// dirtied here after it, in addition to the destination room the sweep's
    /// own audit-fold already dirties. Best-effort:
    /// a dirty-mark failure must not abort a move that already committed.
    ///
    /// That one instant stamps LocusKit's audit event
    /// (`Estate::reanchor_at`), the derived-source fold and both dirty-marks.
    pub fn reanchor_at(
        &self,
        handle: &EstateHandle,
        row_id: &str,
        to_room: Option<&str>,
        to_wing: Option<&str>,
        to_lattice: Option<LatticeAnchor>,
        now: i64,
    ) -> Result<(), VerbDispatchError> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        if to_room.is_none() && to_wing.is_none() && to_lattice.is_none() {
            return Err(VerbError::EmptyReanchor {
                row_id: row_id.to_string(),
            }
            .into());
        }
        let estate = self.estate_for_verb(handle)?;
        let previous = estate.drawer_by_id(row_id)
            .map_err(|e| remap("reanchor", &uuid_to_str(&handle.estate_uuid), e))?;
        let moves_room = to_room.is_some() || to_wing.is_some();
        // The anomaly sweep's unit is the container a drawer sits in
        // (ADR-026): the one it leaves is readable only before the move.
        let container_of = |parent: &str| -> Option<crate::brain::anomaly_flag_sweep::AnomalyContainer> {
            let names = crate::brain::anomaly_flag_sweep::resolve_room_names(estate, std::iter::once(parent));
            let (wing, room) = names.get(parent)?;
            Some(crate::brain::anomaly_flag_sweep::AnomalyContainer {
                node_id: parent.to_string(), wing: wing.clone(), room: room.clone(),
            })
        };
        let prior_container = if moves_room {
            estate.get_drawers(&[row_id]).ok().and_then(|drawers| {
                let drawer = drawers.into_iter().next()?;
                container_of(&drawer.parent_node_id)
            })
        } else {
            None
        };
        estate
            .reanchor_at(row_id, to_room, to_wing, to_lattice, now)
            .map_err(|e| remap("reanchor", &uuid_to_str(&handle.estate_uuid), e))?;
        let current = estate.drawer_by_id(row_id)
            .map_err(|e| remap("reanchor", &uuid_to_str(&handle.estate_uuid), e))?;
        self.fold_derived_source_mutation(handle, previous.as_ref(), current.as_ref(), now)?;
        if moves_room {
            if let Ok(drawers) = estate.get_drawers(&[row_id]) {
                if let Some(drawer) = drawers.into_iter().next() {
                    if let Some(container) = container_of(&drawer.parent_node_id) {
                        let _ = self.mark_anomaly_sweep_container_dirty(handle, &container, now);
                    }
                }
            }
            if let Some(container) = prior_container {
                let _ = self.mark_anomaly_sweep_container_dirty(handle, &container, now);
            }
        }
        Ok(())
    }
}
