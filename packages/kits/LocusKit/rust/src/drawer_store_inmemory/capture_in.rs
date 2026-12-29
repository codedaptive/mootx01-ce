//! Capture inside a transaction, and container-coverage OR-in.
use super::*;

impl DrawerStoreCore {
    /// Resolve one capture inside its source transaction. Implicit selection
    /// takes one state < 3 head by filedAt DESC, id DESC, skipping accepted;
    /// pending is refused by the flip's gate. A named predecessor inherits its
    /// lineage when omitted and rejects a conflicting explicit lineage. Before
    /// writing, any pending sibling refuses with its id; otherwise the named
    /// active, contested or accepted prior supersedes first, then every active
    /// or contested sibling in the same total order. Accepted siblings stay.
    /// All reads use `txn`, including earlier batch writes. HLC order is one
    /// capture genesis followed by the ordered flips, each with its own tunnel.
    pub(super) fn capture_in(
        &self,
        txn: &dyn persistence_kit::storage::StorageTransaction,
        request: &CaptureRequest,
        families: &EstateFingerprintFamilies,
        now: i64,
    ) -> Result<Drawer, LocusKitError> {
        let row_store = txn.row_store();
        let mut drawer = request.drawer.clone();
        if let Some(lineage) = request.lineage_id {
            drawer.lineage_id = lineage;
        }
        let predecessors = if let Some(prior_id) = &request.prior_id {
            let rows = row_store.query(
                T_DRAWERS,
                Some(&text_id_eq(Column::new(T_DRAWERS, "id"), prior_id)),
                &[], None, None,
            ).map_err(LocusKitError::Storage)?;
            let row = preferred_row(&rows, "id", prior_id).ok_or_else(|| LocusKitError::DrawerNotFound {
                id: prior_id.clone(),
            })?;
            let prior = drawer_from_row(row)?;
            if request.lineage_id.is_some_and(|lineage| lineage != prior.lineage_id) {
                return Err(LocusKitError::InvalidContent(
                    "capture lineage must match the named predecessor's lineage".to_string(),
                ));
            }
            drawer.lineage_id = prior.lineage_id;
            // Inspect all implicit-eligible siblings before genesis or any
            // flip. A pending row must not be hidden by a newer active row;
            // accepted siblings are deliberately outside this predicate.
            let rows = row_store.query(
                T_DRAWERS,
                Some(&StoragePredicate::all(vec![
                    id_eq(Column::new(T_DRAWERS, "lineageID"), &prior.lineage_id),
                    StoragePredicate::Not(Box::new(text_id_eq(Column::new(T_DRAWERS, "id"), &drawer.id))),
                    StoragePredicate::Not(Box::new(text_id_eq(Column::new(T_DRAWERS, "id"), &prior.id))),
                    StoragePredicate::Lt(Column::new(T_DRAWERS, "g_state_cluster"), TypedValue::Int(3)),
                ])),
                &[
                    OrderClause::new(Column::new(T_DRAWERS, "filedAt"), OrderDirection::Descending),
                    OrderClause::new(Column::new(T_DRAWERS, "id"), OrderDirection::Descending),
                ],
                None, None,
            ).map_err(LocusKitError::Storage)?;
            let siblings = rows.iter().map(drawer_from_row).collect::<Result<Vec<_>, _>>()?;
            if let Some(pending) = siblings.iter().find(|sibling| sibling.state() == State::Pending) {
                return Err(LocusKitError::DisciplineViolation {
                    from: State::Pending.raw_value(),
                    to: State::Superseded.raw_value(),
                    reason: format!("cannot supersede a pending memory; confirm or reject it first (pending memory {})", pending.id),
                });
            }
            let mut predecessors = vec![prior.id];
            predecessors.extend(siblings.into_iter().map(|sibling| sibling.id));
            predecessors
        } else {
            Self::find_active_predecessor_in(&*row_store, &drawer.lineage_id, &drawer.id)?
                .into_iter().collect()
        };
        if predecessors.is_empty() {
            self.gated_capture(txn, &drawer, now, families)?;
        } else {
            self.add_drawer_with_cascade(
                txn, &drawer, &predecessors, families, request.fold_in_actor.as_deref(), now,
            )?;
        }
        Ok(drawer)
    }

    /// OR every written drawer's bitmaps into its room and wing coverage
    /// rows (spec § 11.5 Option B), after the source transaction commits.
    /// Shared by the single (`add_drawer_with_metadata`) and batch
    /// (`insert_capture_batch_with_metadata`) capture paths, which `add_drawer`
    /// and `insert_capture_batch` delegate to; names are resolved once per
    /// call. An error here is returned
    /// after the commit and does not roll the source writes back.
    pub(super) fn or_in_coverage(&self, drawers: &[Drawer], now: i64) -> Result<(), LocusKitError> {
        let fp_store = ContainerFingerprintStore::new(Arc::clone(&self.storage))?;
        let parents: Vec<String> = drawers.iter().map(|d| d.parent_node_id.clone()).collect();
        let names = self.resolve_node_names(&parents)?;
        for d in drawers {
            let (wing, room) = names.get(&d.parent_node_id).cloned().unwrap_or_default();
            fp_store.or_in(&wing, &room, d.adjective_bitmap, d.operational_bitmap, d.provenance, now)?;
        }
        Ok(())
    }
}
