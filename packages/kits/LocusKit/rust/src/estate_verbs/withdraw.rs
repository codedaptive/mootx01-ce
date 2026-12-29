use crate::adjectives::State;
use crate::error::LocusKitError;
use crate::estate::Estate;
use uuid::Uuid;
use substrate_lib::row_state::RowVerb;

impl Estate {
    // -----------------------------------------------------------------------
    // withdraw
    // -----------------------------------------------------------------------

    /// Withdraw a drawer — move its `State` axis to `Withdrawn`.
    ///
    /// Reads the drawer first and returns `LocusKitError::DrawerNotFound` when
    /// the row id is absent. The transition is one call,
    /// `DrawerStore::mutate_state(State::Withdrawn, RowVerb::Retract)`, which
    /// updates the projected state axis (bits 0–5 of `adjective_bitmap`) and
    /// appends one sealed `AuditEvent` atomically. The sensitivity, exportability
    /// and trust axes are preserved.
    ///
    /// # Parameters
    ///
    /// - `row_id`: the drawer's stable id.
    /// - `reason`: optional free-text justification written verbatim into the
    ///   audit row's `reason` column. When absent, the audit row records a
    ///   default reason that names this verb.
    /// - `now`: deterministic clock value (epoch milliseconds).
    ///
    /// # Errors
    ///
    /// Returns `LocusKitError::DrawerNotFound` when the row id is not
    /// present in the store.
    pub fn withdraw(
        &self,
        row_id: &str,
        reason: Option<&str>,
        now: i64,
    ) -> Result<(), LocusKitError> {
        let drawer =
            self.store
                .get_drawer(row_id)?
                .ok_or_else(|| LocusKitError::DrawerNotFound {
                    id: row_id.to_string(),
                })?;

        let _ = &drawer;

        // Withdrawal is a state transition (to withdrawn, via retract), so it goes
        // through mutate_state, which validates the transition against the
        // automaton. The write gate forbids moving state through a field edit,
        // so this is the correct route.
        let changed_by = self
            .store
            .read_manifest()
            .map(|m| m.owner_identifier)
            .unwrap_or_default();
        let changed_by = if changed_by.is_empty() {
            "estate".to_string()
        } else {
            changed_by
        };

        self.store.mutate_state(
            row_id,
            State::Withdrawn,
            RowVerb::Retract,
            &changed_by,
            Some(reason.unwrap_or("withdrawn via Estate.withdraw")),
            now,
        )?;
        // Merkle rollup after the state change, from the drawer's container: its
        // chest, or the room when the room holds it directly (ADR-027 D1).
        if let Ok(container) = Uuid::parse_str(&drawer.parent_node_id) {
            let _ = self.rollup_merkle_roots(container, now);
        }
        Ok(())
    }
}
