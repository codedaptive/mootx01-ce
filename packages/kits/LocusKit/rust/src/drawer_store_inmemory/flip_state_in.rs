//! `DrawerStoreCore::flip_state_in`.
use super::*;

impl DrawerStoreCore {
    /// The state flip of `mutate_state`, inside the caller's open
    /// transaction: reads the drawer row through `txn`, admits the state
    /// change through the write gate (one HLC tick seeded from `now`), with
    /// the ever-accepted bit 31 as a second write on a move into or out of
    /// accepted, writes the merged adjective and operational bitmaps with
    /// their recomputed `content_fingerprint` (LocusKitSchema v9) in one
    /// update, and appends
    /// the sealed event with `reason`. Every read goes through `txn`, so the
    /// flip sees the transaction's own earlier writes on every backend.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn flip_state_in(
        &self,
        txn: &dyn persistence_kit::storage::StorageTransaction,
        drawer_id: &str,
        new_state: State,
        via: RowVerb,
        changed_by: &str,
        reason: Option<&str>,
        supersession: bool,
        now: i64,
    ) -> Result<(), LocusKitError> {
        let row_store = txn.row_store();
        let id_pred = text_id_eq(Column::new(T_DRAWERS, "id"), drawer_id);
        let rows = row_store
            .query(T_DRAWERS, Some(&id_pred), &[], None, None)
            .map_err(LocusKitError::Storage)?;
        let row = preferred_row(&rows, "id", drawer_id).ok_or_else(|| LocusKitError::DrawerNotFound {
            id: drawer_id.to_string(),
        })?;
        let id_pred = StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(storage_id_text(row.get("id")).unwrap_or_default())); // id-binding: stored-row key
        // S-1: all three bitmaps feed BitmapFields so the gate runs SubstrateLib's
        // full validate (legality + ForbiddenCombinations; cookbook §9.5 and §2.6).
        // The store-level trust rule is SubstrateLib's S-1: an accepted row admits
        // only trust raw 3, 4 and 5 (canonical, derived, proposed) and refuses
        // raws 0-2, 6 (ambient) and 7-63. The estate accept pre-check
        // (`estate_verbs/mutate_at.rs`) enforces the same set.
        let prior = BitmapFields {
            adjective: i64_value_of(row.get("adjectiveBitmap")) as u64,
            operational: i64_value_of(row.get("operationalBitmap")) as u64,
            provenance: i64_value_of(row.get("provenance")) as u64,
        };
        let row_uuid = require_uuid(drawer_id, "drawerId")?;
        // mutate_state does not touch the lattice anchor; before == after.
        let udc = string_value_of(row.get("udcCode"));
        let anchor = substrate_lib::verbs::LatticeAnchor::udc(&udc);
        // Cookbook §2.3: state at bits 0-5. The legal raws are the declared set.
        let state_slot = audit_gate::FieldSlot::with_values(
            audit_gate::Column::Adjective,
            0,
            6,
            "state",
            declared_state_raws::DECLARED,
        );
        // One tick per logical mutation.
        let stamp = crate::stamp::stamp(&mut self.hlc.lock().unwrap(), now)?;
        // A move into or out of accepted also sets the sticky ever-accepted
        // bit 31 (LOCUSKIT_SPEC § S-3 protects the row) as a second write in the
        // same admit, so the sealed event records the mark with the state move
        // and the audit fold agrees with the row.
        let accepted = State::Accepted.raw_value();
        let mut writes = vec![audit_gate::FieldWrite { slot: state_slot, value: new_state.raw_value() }];
        if bit_field::extract_field(prior.adjective as i64, 0, 6) == accepted || new_state.raw_value() == accepted {
            writes.push(audit_gate::FieldWrite { slot: crate::vocabulary::ever_accepted_slot(), value: 1 });
        }
        // Route through the substrate write gate (single-maker HLC and event
        // integrity, TIME_MODEL): RMW the state field into the snapshot, run
        // the basis automaton + I-22, enforce verb/state consistency, and emit
        // the sealed snapshot event.
        let event = audit_gate::admit(
            self.estate_uuid.as_u128(),
            substrate_lib::verbs::RowId(row_uuid.as_u128()),
            substrate_lib::verbs::NounType::Drawer,
            via,
            Some(prior),
            Some(anchor),
            &writes,
            anchor,
            &self.vocabulary,
            stamp,
            changed_by,
            None,
            reason.map(str::to_string),
        )
        .map_err(|v| {
            // Use Display ({}) not Debug ({:?}) so GateViolation's internal type
            // chain (BasisViolation(IllegalTransition(...))) does not appear in
            // user-visible error text. GateViolation::Display emits clean English.
            if supersession {
                LocusKitError::DisciplineViolation {
                    from: i64_value_of(row.get("adjectiveBitmap")) & 0x3F,
                    to: State::Superseded.raw_value(),
                    reason: format!("{}", v),
                }
            } else {
                LocusKitError::InvalidContent(format!("state mutation rejected by gate: {}", v))
            }
        })?;
        // Fold the recomputed content_fingerprint into the SAME update
        // (LocusKitSchema v9) rather than a separate write.
        let mut drawer = drawer_from_row(row)?;
        drawer.adjective_bitmap = event.after_bitmaps.0;
        // The operational column is written from the event too, so a bit 31
        // the gate set lands with the state.
        drawer.operational_bitmap = event.after_bitmaps.1;
        let mut update_vals = BTreeMap::new();
        update_vals.insert("operationalBitmap".to_string(), TypedValue::Bitmap(event.after_bitmaps.1));
        let fingerprint =
            estate_families(&self.estate_uuid).fingerprint(&drawer);
        update_vals.insert(
            "adjectiveBitmap".to_string(),
            TypedValue::Bitmap(event.after_bitmaps.0),
        );
        update_vals.insert(
            "content_fingerprint".to_string(),
            TypedValue::Blob(fingerprint.wire_bytes().to_vec()),
        );
        // Materialized projection + sealed event in the caller's transaction: a
        // failed audit append rolls the update back.
        row_store
            .update(T_DRAWERS, update_vals, &id_pred)
            .map_err(LocusKitError::Storage)?;
        txn.audit_log()
            .append(pk_audit_event_from(&event))
            .map_err(LocusKitError::Storage)?;
        Ok(())
    }
}
