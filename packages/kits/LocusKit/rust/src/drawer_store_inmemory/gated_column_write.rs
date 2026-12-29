//! `DrawerStoreCore::gated_column_write`: one function of 185 lines; stays whole under the small-files conversion's no-logic-change rule.
use super::*;

impl DrawerStoreCore {
    /// Decompose a whole-column replacement value into per-field FieldWrites
    /// for that column's declared slots, then route through the gate. Every
    /// field is validated and the basis combination checked (incl. I-22). The
    /// state field (adjective 0-5) is verb-driven and is excluded: a field edit
    /// can never move state. Mutate is a self-loop on active, pending, contested
    /// and accepted; every other state, including withdrawn, is refused.
    ///
    /// Slots come from the authoritative LocusKit-owned definitions
    /// (substrate basis for adjective; vocabulary::union_slots for
    /// operational/provenance), NOT from the frozen Vocabulary object: the
    /// Rust Vocabulary intentionally does not expose its union, and LocusKit
    /// already owns these slot definitions.
    ///
    /// The stored row is read inside the write's serializable transaction:
    /// its vault-sourced mark, the prior bitmaps the gate checks, the anchor
    /// and the fingerprint input all come from the row the update replaces, so
    /// a write that commits between a read and the update cannot slip a value
    /// past the gate (LOCUSKIT_SPEC § 5, Gated column writes).
    pub(super) fn gated_column_write(
        &self,
        drawer_id: &str,
        column: audit_gate::Column,
        new_column_value: i64,
        changed_by: &str,
        reason: Option<&str>,
        now: i64,
    ) -> Result<(), LocusKitError> {
        let row_uuid = require_uuid(drawer_id, "drawerId")?;
        // Declared slots for this column, excluding the verb-driven state
        // field (adjective shift 0).
        let slots: Vec<audit_gate::FieldSlot> = match column {
            audit_gate::Column::Adjective => audit_gate::basis()
                .into_iter()
                .filter(|s| !(matches!(s.column, audit_gate::Column::Adjective) && s.shift == 0))
                .collect(),
            audit_gate::Column::Operational => crate::vocabulary::union_slots()
                .into_iter()
                .filter(|s| matches!(s.column, audit_gate::Column::Operational))
                .collect(),
            audit_gate::Column::Provenance => crate::vocabulary::union_slots()
                .into_iter()
                .filter(|s| matches!(s.column, audit_gate::Column::Provenance))
                .collect(),
        };
        let id_predicate = text_id_eq(Column::new(T_DRAWERS, "id"), drawer_id);
        let estate_uuid = self.estate_uuid;
        // A refusal raised inside the transaction (a missing drawer, the gate,
        // an undecodable row, an exhausted clock, a refused fact re-grade) is
        // carried out as the LocusKit error it is; the transaction itself sees
        // a storage error and rolls back.
        let mut refusal: Option<LocusKitError> = None;
        let result = self.source_transaction(IsolationLevel::Serializable, now, &mut |txn| {
            refusal = None;
            let rows = txn.row_store();
            let stored = rows.query(T_DRAWERS, Some(&id_predicate), &[], None, None)?;
            let refuse = |refusal: &mut Option<LocusKitError>, error: LocusKitError| {
                *refusal = Some(error);
                Err(persistence_kit::error::StorageError::ConstraintViolation { detail: "gated column write refused".to_string() })
            };
            let Some(row) = preferred_row(&stored, "id", drawer_id) else {
                return refuse(&mut refusal, LocusKitError::DrawerNotFound { id: drawer_id.to_string() });
            };
            let id_predicate = StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(storage_id_text(row.get("id")).unwrap_or_default())); // id-binding: stored-row key
            // The vault-class mark (operational bit 30) is grow-only
            // (LOCUSKIT_SPEC § operationalBitmap bit 30): it has a vocabulary
            // slot, so the gate writes it from the caller's value, and a value
            // built without it would clear a held mark. A held bit 30 is kept on
            // every operational write, and so is the mark of a held row that is
            // vault-sourced (it matches the vault-import rule), so a write that
            // moves the capture channel cannot take an unmarked vault drawer
            // out of the rule: the write sets bit 30 instead.
            let held_vault_sourced = crate::vault_import_rule::is_vault_sourced(
                i64_value_of(row.get("operationalBitmap")),
                Some(&string_value_of(row.get("addedBy"))),
            );
            let value = if matches!(column, audit_gate::Column::Operational) && held_vault_sourced {
                new_column_value | DrawerFeatureFlags::IS_VAULT_CLASS
            } else {
                new_column_value
            };
            // The ever-accepted mark (operational bit 31) is sticky the same
            // way (LOCUSKIT_SPEC § S-3 protects the row): a held bit 31, read in
            // this transaction, is written back whatever the caller sent.
            let value = if matches!(column, audit_gate::Column::Operational)
                && i64_value_of(row.get("operationalBitmap")) & DrawerFeatureFlags::EVER_ACCEPTED != 0
            {
                value | DrawerFeatureFlags::EVER_ACCEPTED
            } else {
                value
            };
            // Read each slot's value out of the incoming column value.
            let writes: Vec<audit_gate::FieldWrite> = slots
                .iter()
                .map(|slot| audit_gate::FieldWrite {
                    slot: slot.clone(),
                    value: bit_field::extract_field(value, slot.shift, slot.width),
                })
                .collect();
            let prior_adj = i64_value_of(row.get("adjectiveBitmap"));
            let prior = BitmapFields {
                adjective: prior_adj as u64,
                operational: i64_value_of(row.get("operationalBitmap")) as u64,
                provenance: i64_value_of(row.get("provenance")) as u64,
            };
            let udc = string_value_of(row.get("udcCode"));
            let anchor = substrate_lib::verbs::LatticeAnchor::udc(&udc);
            let stamp = match crate::stamp::stamp(&mut self.hlc.lock().unwrap(), now) {
                Ok(stamp) => stamp,
                Err(error) => return refuse(&mut refusal, error),
            };
            let event = match audit_gate::admit(
                estate_uuid.as_u128(),
                substrate_lib::verbs::RowId(row_uuid.as_u128()),
                substrate_lib::verbs::NounType::Drawer,
                RowVerb::Mutate,
                Some(prior),
                Some(anchor),
                &writes,
                anchor,
                &self.vocabulary,
                stamp,
                changed_by,
                None,
                reason.map(str::to_string),
            ) {
                Ok(event) => event,
                // The column prints as its lowercase name, the text Swift's
                // `DrawerStore` gives; the violation uses Display so internal
                // Rust type names (BasisViolation, IllegalTransition) do not
                // leak into user-visible messages at the ARIA boundary.
                Err(violation) => return refuse(&mut refusal, LocusKitError::InvalidContent(format!(
                    "{} mutation rejected by gate: {}",
                    match column {
                        audit_gate::Column::Adjective => "adjective",
                        audit_gate::Column::Operational => "operational",
                        audit_gate::Column::Provenance => "provenance",
                    },
                    violation))),
            };
            let (col_name, merged) = match column {
                audit_gate::Column::Adjective => ("adjectiveBitmap", event.after_bitmaps.0),
                audit_gate::Column::Operational => ("operationalBitmap", event.after_bitmaps.1),
                audit_gate::Column::Provenance => ("provenance", event.after_bitmaps.2),
            };
            // Fold the recomputed content_fingerprint into the SAME update
            // (LocusKitSchema v9) rather than a separate write; its input is the
            // row read above with this write's merged column.
            let mut drawer = match drawer_from_row(row) {
                Ok(drawer) => drawer,
                Err(error) => return refuse(&mut refusal, error),
            };
            match column {
                audit_gate::Column::Adjective => drawer.adjective_bitmap = merged,
                audit_gate::Column::Operational => drawer.operational_bitmap = merged,
                audit_gate::Column::Provenance => drawer.provenance = merged,
            }
            let families = estate_families(&estate_uuid);
            let mut update_vals = BTreeMap::new();
            update_vals.insert(col_name.to_string(), TypedValue::Bitmap(merged));
            update_vals.insert("content_fingerprint".to_string(),
                TypedValue::Blob(families.fingerprint(&drawer).wire_bytes().to_vec()));
            // Materialized projection + sealed audit event: both writes are atomic in
            // this transaction. If the audit append fails the projection update is
            // rolled back: no unaudited state.
            rows.update(T_DRAWERS, update_vals, &id_predicate)?;
            txn.audit_log().append(pk_audit_event_from(&event))?;
            // An access-field change (bits 6-23) re-grades the drawer's facts in
            // this same transaction (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE), one
            // event and one HLC per fact written, plus one for each accepted
            // fact a tightening demotes: the audit cursor is exclusive across
            // ties, so the events never share a stamp.
            if matches!(column, audit_gate::Column::Adjective)
                && crate::fact_source_regrade::triggers(prior_adj, merged)
            {
                // A tightening also contests the accepted facts it reaches
                // (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope, Accepted facts);
                // their count, with the count of facts whose filed-access floor
                // held them above a relaxation (LOCUSKIT_SPEC §
                // FACT_SOURCE_REGRADE, Count), is reported to the operator.
                // Two refusals, carried out separately: an exhausted clock as
                // `HlcCounterExhausted` (as the Swift write throws it), and a
                // re-grade the gate refuses as `InvalidContent`.
                let outcome = crate::fact_source_regrade::apply(drawer_id, Some(prior_adj),
                    rows.as_ref(), txn.audit_log().as_ref(), estate_uuid, changed_by,
                    crate::fact_source_regrade::regraded, false, &mut || match self.hlc.lock().unwrap().send(now) {
                        Ok(stamp) => Ok(stamp),
                        Err(error) => {
                            refusal = Some(LocusKitError::HlcCounterExhausted);
                            Err(crate::inbound_sync::clock_refusal(error))
                        }
                    })
                    .inspect_err(|error| if let Some(error) = crate::regrade_refusal::refusal(error) {
                        refusal = Some(error);
                    })?;
                if let Some(summary) = outcome.summary() {
                    eprintln!("[locus_kit] source re-grade: {summary}");
                }
            }
            Ok(())
        });
        if let Some(error) = refusal { return Err(error); }
        result.map_err(LocusKitError::Storage)
    }
}
