//! Drawer insert with its supersession cascade, and the lineage reads it uses.
use super::*;

impl DrawerStoreCore {
    /// `lineage_chain` through a chosen row store: the shared store, or an open
    /// transaction's own rows (`expunge_gated` reads the chain inside its
    /// transaction, LOCUSKIT_SPEC § 5 B-8b).
    pub(super) fn lineage_chain_in(row_store: &dyn RowStore, drawer_id: &str) -> Result<Vec<String>, LocusKitError> {
        // Step 1: look up the drawer's lineageID.
        let rows = row_store
            .query_projected(
                T_DRAWERS,
                &["id", "lineageID"],
                Some(&text_id_eq(Column::new(T_DRAWERS, "id"), drawer_id)),
                &[],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        let lineage_id = match preferred_row(&rows, "id", drawer_id).and_then(|r| r.get("lineageID")) {
            Some(TypedValue::Text(s)) if !s.is_empty() => s.clone(),
            _ => return Ok(vec![]),
        };
        // Step 2: query all drawers sharing this lineageID.
        let chain = row_store
            .query_projected(
                T_DRAWERS,
                &["id"],
                Some(&text_id_eq(Column::new(T_DRAWERS, "lineageID"), &lineage_id)),
                &[],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(chain.iter().map(|r| storage_id_text(r.get("id")).unwrap_or_default()).collect())
    }

    /// Find the newest implicit live predecessor (state < 3: active, pending
    /// or contested), excluding the successor, through transaction-owned rows.
    /// Selection is filedAt DESC, id DESC, limited to one row on every backend.
    /// Accepted is skipped; pending is selected but its state flip refuses
    /// without a source write. Earlier batch writes are visible.
    pub(super) fn find_active_predecessor_in(
        row_store: &dyn RowStore,
        lineage_id: &Uuid,
        excluding_id: &str,
    ) -> Result<Option<String>, LocusKitError> {
        let rows = row_store
            .query(
                T_DRAWERS,
                Some(&StoragePredicate::all(vec![
                    id_eq(Column::new(T_DRAWERS, "lineageID"), lineage_id),
                    // The excluded row in every spelling: the lineage match is
                    // spelling-tolerant, so its own twin must not answer.
                    StoragePredicate::Not(Box::new(text_id_eq(Column::new(T_DRAWERS, "id"), excluding_id))),
                    StoragePredicate::Lt(
                        Column::new(T_DRAWERS, "g_state_cluster"),
                        TypedValue::Int(3),
                    ),
                ])),
                &[
                    OrderClause::new(Column::new(T_DRAWERS, "filedAt"), OrderDirection::Descending),
                    OrderClause::new(Column::new(T_DRAWERS, "id"), OrderDirection::Descending),
                ],
                Some(1),
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(rows.first().map(|r| storage_id_text(r.get("id")).unwrap_or_default()))
    }

    /// Successor genesis followed by one directed supersedes tunnel and
    /// flip/audit per predecessor inside the caller's ONE source transaction.
    /// The caller orders a named prior first, then siblings by filedAt DESC,
    /// id DESC. Every row and audit handle belongs to `txn`. The state gate
    /// admits active, contested and accepted; any refused flip rolls back the
    /// entire source transaction, including earlier captures of a batch.
    pub(super) fn add_drawer_with_cascade(
        &self,
        txn: &dyn persistence_kit::storage::StorageTransaction,
        new_drawer: &Drawer,
        prior_ids: &[String],
        families: &EstateFingerprintFamilies,
        fold_in_actor: Option<&str>,
        now: i64,
    ) -> Result<(), LocusKitError> {
        let row_store = txn.row_store();
        // Every flip and tunnel takes the same provenance: the call's actor
        // and clock for fold-in, the successor's for an ordinary capture.
        let audit_now = if fold_in_actor.is_some() { now } else { new_drawer.filed_at };
        let reason = if fold_in_actor.is_some() {
            format!("fold-in reconsolidation, vague lineage {}",
                uuid_text(&new_drawer.lineage_id))
        } else {
            Self::supersession_reason(new_drawer)
        };
        self.gated_capture(txn, new_drawer, audit_now, families)?;
        for prior_id in prior_ids {
            let mut tunnel = Self::supersedes_tunnel(&*row_store, new_drawer, prior_id)?;
            if let Some(actor) = fold_in_actor {
                tunnel.added_by = actor.to_string();
                tunnel.filed_at = audit_now;
            }
            let tunnel = stamped_tunnel(&*row_store, &tunnel)?;
            row_store.insert(T_TUNNELS, tunnel_values(&tunnel)).map_err(LocusKitError::Storage)?;
            self.flip_state_in(
                txn,
                prior_id,
                State::Superseded,
                RowVerb::Supersede,
                fold_in_actor.unwrap_or(&new_drawer.added_by),
                Some(&reason),
                true,
                audit_now,
            )?;
        }
        Ok(())
    }
}
