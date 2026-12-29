use crate::error::LocusKitError;
use crate::estate::Estate;
use super::audit_verbs;

impl Estate {
    /// Append an encode-completion audit marker for one encode drain unit.
    /// Called by the GLK drain worker's on_encoded hook; delegates to
    /// `DrawerStore::append_encode_complete_marker`, which seals an
    /// informational audit event (verb `encodeComplete`, actor `encode_worker`,
    /// reason `session=<id> rows=<n>`) with no bitmap change.
    pub fn append_encode_complete_marker(
        &self,
        first_drawer_id: &str,
        row_count: usize,
        unit_session_id: &str,
        completed_at: i64,
    ) -> Result<(), LocusKitError> {
        self.store.append_encode_complete_marker(
            first_drawer_id,
            row_count,
            unit_session_id,
            completed_at,
        )
    }

    /// Append a reindex-completion marker at the tier-3 boundary of a cycle.
    pub fn append_reindex_complete_marker(
        &self,
        row_count: usize,
        unit_session_id: &str,
        completed_at: i64,
    ) -> Result<(), LocusKitError> {
        self.store
            .append_reindex_complete_marker(row_count, unit_session_id, completed_at)
    }

    /// Estate-wide audit page in HLC order, strictly after `after` (None =
    /// from the beginning), capped at `limit`. The timing derivation pages
    /// through the log with this watermark.
    pub fn audit_events(
        &self,
        after: Option<substrate_types::hlc::HLC>,
        limit: usize,
    ) -> Result<Vec<substrate_lib::verbs::AuditEvent>, LocusKitError> {
        self.store.audit_events(after, limit)
    }

    /// Append a dream-cycle bracket marker. `verb` is `dreamStart` or
    /// `dreamEnd`; both ends of a cycle carry the same session id so
    /// CYCLE-dreamt time is attributable from the audit log alone.
    pub fn append_dream_cycle_marker(
        &self,
        verb: &str,
        unit_session_id: &str,
        marked_at: i64,
    ) -> Result<(), LocusKitError> {
        // Reject an unknown verb before opening a transaction, so no caller
        // (dream markers included) writes an arbitrary verb.
        audit_verbs::validate(verb, &audit_verbs::DREAM_CYCLE)?;
        self.store.append_dream_cycle_marker(verb, unit_session_id, marked_at)
    }

    /// Append an arbitrary audit event to this estate's audit log.
    ///
    /// The underlying storage operation is identical to `seal_expunge_audit` —
    /// both call the DrawerStore's audit-append path. The distinct name signals
    /// the different semantic intent at the call site: `seal_expunge_audit`
    /// closes a deferred expunge event; `append_audit_event` records
    /// supplementary events such as the dataset table-drop that accompanies
    /// an erase of a `ContentKind::Dataset` handle.
    pub fn append_audit_event(
        &self,
        event: &substrate_lib::verbs::AuditEvent,
    ) -> Result<(), LocusKitError> {
        // Delegates to seal_expunge_audit because both operations are
        // audit-log appends — DrawerStore exposes no separate generic-append
        // method, and introducing one would require changes to every
        // DrawerStore conformer. The semantic distinction lives in the verb
        // string inside the AuditEvent, not in the storage path.
        self.store.seal_expunge_audit(event)
    }

    /// Construct and append a supplementary audit event derived from an
    /// existing (unsealed) event, using a caller-supplied verb and reason.
    ///
    /// This is the only correct way for the GLK coordinator to append
    /// side-channel audit events (such as "datasetTableDrop") without direct
    /// access to `substrate_lib`, which is a LocusKit-layer dependency that GLK
    /// does not take. The coordinator passes the `unsealed_event` it already holds
    /// from `estate.expunge()`; this method computes the deterministic
    /// `event_id` (SHA-256 content-ID over the wire fields) and appends.
    ///
    /// Append failure is returned to the caller. The GLK coordinator logs it and
    /// swallows it, so tombstone step-3 sealing can still proceed.
    ///
    /// Used by: `GeniusLocusKit::coordinator::expunge` Step 2.5.
    pub fn append_supplementary_audit(
        &self,
        from: &substrate_lib::verbs::AuditEvent,
        verb: &str,
        reason: &str,
    ) -> Result<(), LocusKitError> {
        // Reject an unknown verb before computing the content-ID or constructing
        // the event, as append_dream_cycle_marker does.
        audit_verbs::validate(verb, &audit_verbs::SUPPLEMENTARY)?;
        let event_id = substrate_lib::audit_gate::content_id(
            from.estate_uuid,
            from.row_id,
            &from.hlc,
            verb,
            from.after_bitmaps,
            from.after_lattice_anchor,
        );
        let event = substrate_lib::verbs::AuditEvent {
            event_id,
            estate_uuid: from.estate_uuid,
            row_id: from.row_id,
            hlc: from.hlc,
            verb: verb.to_string(),
            before_bitmaps: None,
            after_bitmaps: from.after_bitmaps,
            before_lattice_anchor: None,
            after_lattice_anchor: from.after_lattice_anchor,
            actor: from.actor.clone(),
            reason: Some(reason.to_string()),
        };
        self.store.seal_expunge_audit(&event)
    }
}
