//! Gated capture preparation and batch validation.
use super::*;

impl DrawerStoreCore {
    /// Emit a gated capture (genesis) event for a new drawer and insert
    /// its materialized projection row. Capture has no prior state, so it
    /// routes through `audit_gate::admit` with verb=Capture and prior=None:
    /// the gate validates the initial state (Active/Pending), runs the
    /// basis/forbidden-combination check (I-22 included), and seals the
    /// genesis snapshot. Every declared slot of all three columns —
    /// INCLUDING the state slot, which only capture may set — is
    /// decomposed from the drawer's bitmaps. This makes the audit log
    /// self-sufficient from birth (cold-rebuild + federation need it).
    pub(super) fn gated_capture(
        &self,
        txn: &dyn persistence_kit::storage::StorageTransaction,
        drawer: &Drawer,
        now: i64,
        families: &EstateFingerprintFamilies,
    ) -> Result<(), LocusKitError> {
        let (drawer_row, audit_row) = self.prepare_capture(drawer, now, families)?;
        txn.row_store().insert(T_DRAWERS, drawer_row).map_err(LocusKitError::Storage)?;
        txn.audit_log().append(audit_row).map_err(LocusKitError::Storage)?;
        Ok(())
    }

    /// The two rows of a gated capture: the drawer's projection row and its
    /// sealed genesis audit event, admitted through the write gate with one
    /// HLC tick seeded from `now`. Pure apart from the tick; the caller writes
    /// both through transaction-owned handles in `gated_capture`, whether
    /// single or batch. `families` is the estate's fingerprint
    /// families, built once per call site (once per batch for
    /// `insert_capture_batch`) because generating them is the costly part of
    /// a fingerprint. A gate rejection is worded by `capture_rejected`.
    fn prepare_capture(
        &self,
        drawer: &Drawer,
        now: i64,
        families: &EstateFingerprintFamilies,
    ) -> Result<(BTreeMap<String, TypedValue>, PkAuditEvent), LocusKitError> {
        let row_uuid = require_uuid(&drawer.id, "id")?;

        let mut writes: Vec<audit_gate::FieldWrite> = Vec::new();
        // Adjective: all basis slots, state INCLUDED (capture sets it).
        for slot in audit_gate::basis() {
            if matches!(slot.column, audit_gate::Column::Adjective) {
                let value =
                    bit_field::extract_field(drawer.adjective_bitmap, slot.shift, slot.width);
                writes.push(audit_gate::FieldWrite { slot, value });
            }
        }
        for slot in crate::vocabulary::union_slots() {
            let (col_value, is_match) = match slot.column {
                audit_gate::Column::Operational => (drawer.operational_bitmap, true),
                audit_gate::Column::Provenance => (drawer.provenance, true),
                audit_gate::Column::Adjective => (0, false),
            };
            if is_match {
                let value = bit_field::extract_field(col_value, slot.shift, slot.width);
                writes.push(audit_gate::FieldWrite { slot, value });
            }
        }

        // Carry the drawer's varied Q-ID into the sealed anchor (not just the
        // often-uniform UDC class) so the matrix O/T lanes get per-content signal.
        let anchor = substrate_lib::verbs::LatticeAnchor::udc_qid(
            &drawer.udc_code,
            drawer.wikidata_qid.as_deref().unwrap_or(""),
        );
        let stamp = crate::stamp::stamp(&mut self.hlc.lock().unwrap(), now)?;

        let event = audit_gate::admit(
            self.estate_uuid.as_u128(),
            substrate_lib::verbs::RowId(row_uuid.as_u128()),
            substrate_lib::verbs::NounType::Drawer,
            RowVerb::Capture,
            None,
            None,
            &writes,
            anchor,
            &self.vocabulary,
            stamp,
            &drawer.added_by,
            None,
            None,
        )
        // Use Display ({}) not Debug ({:?}) at all gate boundaries so internal
        // Rust type names never reach user-visible error messages.
        .map_err(|v| LocusKitError::InvalidContent(Self::capture_rejected(&v)))?;

        // Materialized projection row + sealed genesis event; the caller
        // writes both in one transaction, so a failed audit append rolls the
        // drawer insert back: no unaudited state.
        // The fingerprint is persisted at capture time, so fingerprints_captured_in
        // and fingerprint_bit_series do not recompute it (LocusKitSchema v9).
        let fingerprint = families.fingerprint(drawer);
        let drawer_row = drawer_values(drawer, &fingerprint);
        let audit_row = pk_audit_event_from(&event);
        Ok((drawer_row, audit_row))
    }

    /// The non-empty field checks `add_drawer` makes, for the public batch
    /// writers (callers other than `Estate::capture_batch` reach them too).
    pub(super) fn validate_batch_drawers(drawers: &[Drawer]) -> Result<(), LocusKitError> {
        for d in drawers {
            validate_non_empty(&d.parent_node_id, "parent_node_id")?;
            validate_non_empty(&d.content, "content")?;
            validate_non_empty(&d.added_by, "addedBy")?;
            validate_non_empty(&d.embedding_model_id, "embeddingModelID")?;
        }
        Ok(())
    }

    /// Gate-rejection wording of every gated capture, single or batch.
    fn capture_rejected(v: &dyn std::fmt::Display) -> String {
        format!("capture rejected by gate: {v}")
    }

    /// The audit reason the supersession cascade records on the predecessor's state flip.
    /// The lineage is uppercase hyphenated (`uuid_text`), Swift's `uuidString` form.
    pub(super) fn supersession_reason(d: &Drawer) -> String {
        format!("supersession cascade, lineageID {}", uuid_text(&d.lineage_id))
    }
}
