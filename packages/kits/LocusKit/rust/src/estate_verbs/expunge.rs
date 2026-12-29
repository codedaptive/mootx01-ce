use crate::error::LocusKitError;
use crate::estate::Estate;
use uuid::Uuid;

impl Estate {
    // -----------------------------------------------------------------------
    // expunge
    // -----------------------------------------------------------------------

    /// Expunge a drawer, with optional deferred audit seal.
    ///
    /// When `seal_audit` is `true` (the default for direct LocusKit callers),
    /// the audit event is sealed inside this call, keeping the single-call
    /// atomic contract.
    ///
    /// When `seal_audit` is `false` (the GLK orchestration path), the gate-
    /// produced event is returned unsealed. The caller seals via
    /// `seal_expunge_audit` after the cross-kit vector delete succeeds, or via
    /// `seal_expunge_orphan_audit` if it fails. This satisfies the §B-2a audit
    /// ordering invariant: success audit seals only after the full expunge
    /// (storage + cross-kit delete) completes.
    ///
    /// The `now` parameter is epoch milliseconds (same unit as `capture` and
    /// `withdraw`). Passing it explicitly makes the operation deterministic —
    /// callers use their own clock snapshot.
    ///
    /// Returns the full `ExpungeOutcome`: `event` is the gate-produced audit
    /// event (sealed when `seal_audit` was true, unsealed otherwise; `None`
    /// when the target was skipped);
    /// `skipped_above_unlock` counts records whose tier, read up, exceeds
    /// `sensitivity_ceiling`, the caller's unlock (LOCUSKIT_SPEC § B-8c);
    /// `skipped_not_exportable` counts records skipped as not public under
    /// `exportable_only`, the caller's exportable-only posture;
    /// `refused_sibling_ids` names every lineage member within the unlock not
    /// tombstoned: S-3-refused (rows that were ever accepted), id-refused (an
    /// id that is not a hyphenated UUID) or gate-refused (a corrupt row only);
    /// `scrubbed_ids` names the target and every sibling scrubbed, the set GLK
    /// scopes its cross-kit delete to. Invariant (SPEC B-8b): an expunge that
    /// refused a sibling is not a success, and a layer that summarises it as one
    /// is the defect. Every caller must consume the outcome and propagate, or
    /// explicitly acknowledge, the refusal.
    pub fn expunge(
        &self,
        row_id: &str,
        reason: &str,
        confirmation: bool,
        now: i64,
        seal_audit: bool,
        sensitivity_ceiling: crate::adjectives::AdjectiveSensitivity,
        exportable_only: bool,
    ) -> Result<crate::drawer_store::ExpungeOutcome, LocusKitError> {
        if !confirmation {
            return Err(LocusKitError::InvalidContent(
                "expunge requires confirmation: true (destructive op)".to_string(),
            ));
        }
        // Resolve to validate existence before the destructive op; the
        // target's container seeds the Merkle rollup set below.
        let target = self.store.get_drawer(row_id)?
            .ok_or_else(|| LocusKitError::DrawerNotFound {
                id: row_id.to_string(),
            })?;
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
        let reason_opt = if reason.is_empty() {
            Some("expunged via Estate.expunge")
        } else {
            Some(reason)
        };
        let outcome = self.store
            .expunge_gated(row_id, &changed_by, reason_opt, now, seal_audit, sensitivity_ceiling, exportable_only)?;
        // Merkle rollup after expunge. Roll up every container that held a member
        // the expunge scrubbed, not just the container of the initiating drawer, so
        // cross-room lineage expunge keeps every affected room's root correct. The
        // members are the outcome's `scrubbed_ids`, which the expunge read inside its
        // own transaction (LOCUSKIT_SPEC § 5 B-8b); a tombstoned row keeps its
        // parent_node_id, so each container is read after the expunge. Each
        // member's container: its chest, or the room when the room holds it
        // directly (ADR-027 D1). The target's container, read before the expunge, is
        // included whenever the target was scrubbed; a skipped target wrote nothing,
        // so no container's root moved.
        let mut affected_container_ids: std::collections::HashSet<Uuid> = if outcome.scrubbed_ids.is_empty() {
            std::collections::HashSet::new()
        } else {
            Uuid::parse_str(&target.parent_node_id).into_iter().collect()
        };
        for id in &outcome.scrubbed_ids {
            if let Ok(Some(d)) = self.store.get_drawer(id) {
                if let Ok(container) = Uuid::parse_str(&d.parent_node_id) {
                    affected_container_ids.insert(container);
                }
            }
        }
        for container in affected_container_ids {
            let _ = self.rollup_merkle_roots(container, now);
        }
        // Invariant (SPEC B-8b): an expunge that refused a sibling is not a
        // success, and a layer that summarises it as one is the defect. The outcome
        // (event, refused_sibling_ids and the two skip counts) is returned whole so
        // GLK can scope its cross-kit vector delete to the scrubbed members and
        // report a partial expunge as partial.
        Ok(outcome)
    }
}
