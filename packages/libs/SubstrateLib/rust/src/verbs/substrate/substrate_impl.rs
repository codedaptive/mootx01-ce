// Kept whole past 150 lines: one impl block; the small-files rule puts each impl block in one file (S-535).

use std::collections::HashMap;

use substrate_types::hlc::HLC;
use crate::substrate_lib_telemetry::{
    emit_verb_capture_count,
    emit_verb_mutate_count,
    emit_verb_withdraw_count,
    emit_verb_expunge_count,
    emit_verb_recall_count,
    emit_verb_reanchor_count,
};
use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::{MatrixF, MatrixO, MatrixT, RowBitmaps};
use substrate_types::row::{Row, RowId};
use substrate_types::audit_event::AuditEvent;
use crate::verbs::{can_transition, LatticeAnchor, MutationKind, NounType, RowState, SubstrateError};
use crate::verbs::is_legal_row_state::is_legal_row_state;
use crate::verbs::set_state_field::set_state_field;
use super::Substrate;

#[cfg(test)]
mod substrate_impl_tests;

impl Substrate {
    /// Creates the substrate for one estate, with an empty row set and audit
    /// log and the row-id counter at 0. `estate_uuid`'s high 64 bits prefix
    /// every row id; `hlc` is the starting clock for audit events.
    ///
    /// Contract: one `Substrate` per estate (SUBSTRATELIB_SPEC § 5.1). Row ids
    /// come from this instance's own counter, so two instances on the same
    /// estate mint colliding row ids. Nothing here detects a second instance;
    /// the owner of the estate holds exactly one.
    pub fn new(estate_uuid: u128, hlc: HLC) -> Self {
        Self {
            estate_uuid,
            rows: HashMap::new(),
            audit_events: Vec::new(),
            hlc,
            row_count_active: 0,
            matrix_f: MatrixF::new(),
            matrix_o: MatrixO::new(),
            matrix_t: MatrixT::default(),
            next_row_seq: 0,
        }
    }

    fn alloc_row_id(&mut self) -> RowId {
        let seq = self.next_row_seq;
        self.next_row_seq = self.next_row_seq.wrapping_add(1);
        // Deterministic 128-bit id: estate_uuid (high 64) | seq (low 64).
        let high = (self.estate_uuid >> 64) as u64;
        RowId(((high as u128) << 64) | (seq as u128))
    }

    // ============================================================
    // § 10.1 — capture
    // ============================================================

    /// - `ts`: Caller-supplied epoch seconds for telemetry.
    ///   Pass `SystemTime::now()` at the verb boundary.
    ///   Default 0.0 is intentionally not provided here — Rust callers
    ///   must be explicit. SubstrateLib never reads a clock internally.
    pub fn capture(
        &mut self,
        noun_type: NounType,
        adjective_bitmap: i64,
        operational_bitmap: i64,
        provenance_bitmap: i64,
        lattice_anchor: LatticeAnchor,
        fingerprint: Fingerprint256,
        lineage_id: Option<RowId>,
        content: Option<Vec<u8>>,
        actor: &str,
        ts: f64,
    ) -> Result<RowId, SubstrateError> {
        if lattice_anchor.is_null() {
            return Err(SubstrateError::MissingLatticeAnchor);
        }

        let initial_state = if noun_type == NounType::Proposal {
            RowState::Pending
        } else {
            RowState::Active
        };

        if let Some(err) = is_legal_row_state(initial_state, adjective_bitmap, operational_bitmap) {
            return Err(err);
        }
        let stamp = self.hlc.advanced().map_err(SubstrateError::CounterExhausted)?;

        let row_id = self.alloc_row_id();
        let row = Row {
            id: row_id,
            noun_type,
            state: initial_state,
            adjective_bitmap,
            operational_bitmap,
            provenance_bitmap,
            fingerprint,
            lattice_anchor,
            lineage_id,
            content,
        };
        self.rows.insert(row_id, row);
        if initial_state != RowState::Tombstoned {
            self.row_count_active = self.row_count_active.wrapping_add(1);
        }

        // F-matrix increment: every (field, bit) the row has set
        // contributes +1.
        let rb = RowBitmaps::new(adjective_bitmap, operational_bitmap, provenance_bitmap);
        self.matrix_f.apply_row(1, |f, b| rb.bit(f, b));
        // O-matrix increment: every ordered pair of (field, value)
        // in the row contributes +1.
        self.matrix_o.apply_row(1, &rb.field_values());

        self.append_audit(
            stamp, "capture", row_id, None,
            (adjective_bitmap, operational_bitmap, provenance_bitmap),
            None, lattice_anchor, actor);

        // Telemetry — off-path cost: single AtomicBool::load(Acquire) + branch.
        // StatSample is never constructed when monitoring is disabled.
        emit_verb_capture_count(&format!("{}", noun_type as u8), ts);

        Ok(row_id)
    }

    // ============================================================
    // § 10.2 — reanchor
    // ============================================================

    pub fn reanchor(
        &mut self,
        row_id: RowId,
        new_lattice_anchor: LatticeAnchor,
        actor: &str,
        ts: f64,
    ) -> Result<(), SubstrateError> {
        let row = self.rows.get_mut(&row_id).ok_or(SubstrateError::RowNotFound(row_id))?;
        if row.state == RowState::Tombstoned {
            return Err(SubstrateError::AlreadyTombstoned(row_id));
        }
        if new_lattice_anchor.is_null() {
            return Err(SubstrateError::MissingLatticeAnchor);
        }
        let stamp = self.hlc.advanced().map_err(SubstrateError::CounterExhausted)?;
        let old_anchor = row.lattice_anchor;
        let before = (row.adjective_bitmap, row.operational_bitmap, row.provenance_bitmap);
        let after = before;
        row.lattice_anchor = new_lattice_anchor;
        self.append_audit(stamp, "reanchor", row_id, Some(before), after,
                           Some(old_anchor), new_lattice_anchor, actor);

        // Telemetry — off-path cost: single AtomicBool::load(Acquire) + branch.
        emit_verb_reanchor_count(ts);

        Ok(())
    }

    // ============================================================
    // § 10.3 — mutate
    // ============================================================

    pub fn mutate(
        &mut self,
        row_id: RowId,
        mutation_kind: MutationKind,
        new_adjective_bitmap: i64,
        new_operational_bitmap: Option<i64>,
        new_provenance_bitmap: Option<i64>,
        actor: &str,
        ts: f64,
    ) -> Result<(), SubstrateError> {
        let row = self.rows.get_mut(&row_id).ok_or(SubstrateError::RowNotFound(row_id))?;
        if row.state == RowState::Tombstoned {
            return Err(SubstrateError::AlreadyTombstoned(row_id));
        }
        let new_state_raw = (new_adjective_bitmap & 0x3F) as u8;
        let new_state = RowState::from_raw(new_state_raw)
            .ok_or_else(|| SubstrateError::ForbiddenStateCombination(
                format!("unknown state raw {new_state_raw}")))?;
        let verb = mutation_kind.token();
        if !can_transition(row.state, new_state, verb) {
            return Err(SubstrateError::InvalidStateTransition {
                from: row.state, to: new_state, verb: verb.to_string(),
            });
        }
        let next_operational = new_operational_bitmap.unwrap_or(row.operational_bitmap);
        if let Some(err) = is_legal_row_state(new_state, new_adjective_bitmap, next_operational) {
            return Err(err);
        }
        let stamp = self.hlc.advanced().map_err(SubstrateError::CounterExhausted)?;
        let before = (row.adjective_bitmap, row.operational_bitmap, row.provenance_bitmap);
        let was_active = row.state != RowState::Tombstoned;
        let lattice_anchor = row.lattice_anchor;

        row.state = new_state;
        row.adjective_bitmap = new_adjective_bitmap;
        if let Some(op) = new_operational_bitmap {
            row.operational_bitmap = op;
        }
        if let Some(pr) = new_provenance_bitmap {
            row.provenance_bitmap = pr;
        }
        let after = (
            row.adjective_bitmap,
            row.operational_bitmap,
            row.provenance_bitmap,
        );

        let now_active = row.state != RowState::Tombstoned;
        if was_active && !now_active {
            self.row_count_active = self.row_count_active.wrapping_sub(1);
        } else if !was_active && now_active {
            self.row_count_active = self.row_count_active.wrapping_add(1);
        }

        // Matrix update: delta against old vs new bitmaps.
        let before_rb = RowBitmaps::new(before.0, before.1, before.2);
        self.matrix_f.apply_row(-1, |f, b| before_rb.bit(f, b));
        let after_rb = RowBitmaps::new(after.0, after.1, after.2);
        self.matrix_f.apply_row(1, |f, b| after_rb.bit(f, b));
        self.matrix_o.apply_row(-1, &before_rb.field_values());
        self.matrix_o.apply_row(1, &after_rb.field_values());

        let verb_full = format!("mutate.{}", verb);
        self.append_audit(stamp, &verb_full, row_id, Some(before), after,
                           Some(lattice_anchor), lattice_anchor, actor);

        // Telemetry — off-path cost: single AtomicBool::load(Acquire) + branch.
        emit_verb_mutate_count(verb, ts);

        Ok(())
    }

    // ============================================================
    // § 10.4 — withdraw
    // ============================================================

    pub fn withdraw(&mut self, row_id: RowId, actor: &str, ts: f64) -> Result<(), SubstrateError> {
        let row = self.rows.get_mut(&row_id).ok_or(SubstrateError::RowNotFound(row_id))?;
        if !can_transition(row.state, RowState::Withdrawn, "withdraw") {
            return Err(SubstrateError::InvalidStateTransition {
                from: row.state, to: RowState::Withdrawn, verb: "withdraw".into(),
            });
        }
        let stamp = self.hlc.advanced().map_err(SubstrateError::CounterExhausted)?;
        let before = (row.adjective_bitmap, row.operational_bitmap, row.provenance_bitmap);
        let lattice_anchor = row.lattice_anchor;
        let new_adj = set_state_field(row.adjective_bitmap, 18); // withdrawn
        row.state = RowState::Withdrawn;
        row.adjective_bitmap = new_adj;
        let after = (new_adj, before.1, before.2);

        // Matrix update: delta against old vs new bitmaps. Withdraw changes
        // the state field in the adjective bitmap, so both matrix_f (bit-slice)
        // and matrix_o (field-value ordinal) must reflect the new state or
        // downstream bitmap queries will produce stale bucket counts.
        let before_rb = RowBitmaps::new(before.0, before.1, before.2);
        self.matrix_f.apply_row(-1, |f, b| before_rb.bit(f, b));
        self.matrix_o.apply_row(-1, &before_rb.field_values());
        let after_rb = RowBitmaps::new(after.0, after.1, after.2);
        self.matrix_f.apply_row(1, |f, b| after_rb.bit(f, b));
        self.matrix_o.apply_row(1, &after_rb.field_values());

        self.append_audit(stamp, "withdraw", row_id, Some(before), after,
                           Some(lattice_anchor), lattice_anchor, actor);

        // Telemetry — off-path cost: single AtomicBool::load(Acquire) + branch.
        emit_verb_withdraw_count(ts);

        Ok(())
    }

    // ============================================================
    // § 10.5 — expunge
    // ============================================================

    pub fn expunge(
        &mut self,
        row_id: RowId,
        reason: &str,
        actor: &str,
        ts: f64,
    ) -> Result<(), SubstrateError> {
        let row = self.rows.get_mut(&row_id).ok_or(SubstrateError::RowNotFound(row_id))?;
        if row.state == RowState::Tombstoned {
            return Err(SubstrateError::AlreadyTombstoned(row_id));
        }
        // S-3 (cookbook § 9.3, § 9.4, § 10.5): an accepted row is never expunged
        // while it is accepted. The expunge path is closed for it; a row that has
        // left accepted (withdraw, supersede, contest, decay) is expunged from its
        // new state. Expunge checks S-3 directly and does not consult
        // can_transition, whose table carries the matching (contested, expunge)
        // edge for Substrate.mutate/withdraw callers.
        if row.state == RowState::Accepted {
            return Err(SubstrateError::InvalidStateTransition {
                from: RowState::Accepted,
                to: RowState::Tombstoned,
                verb: "expunge".to_string(),
            });
        }
        let stamp = self.hlc.advanced().map_err(SubstrateError::CounterExhausted)?;
        let before = (row.adjective_bitmap, row.operational_bitmap, row.provenance_bitmap);
        let lattice_anchor = row.lattice_anchor;
        let was_active = row.state != RowState::Tombstoned;
        let new_adj = set_state_field(row.adjective_bitmap, 33); // tombstoned
        row.state = RowState::Tombstoned;
        row.adjective_bitmap = new_adj;
        row.content = None;
        let after = (new_adj, before.1, before.2);
        if was_active {
            self.row_count_active = self.row_count_active.wrapping_sub(1);
        }

        // Matrix decrement: row no longer contributes.
        let before_rb = RowBitmaps::new(before.0, before.1, before.2);
        self.matrix_f.apply_row(-1, |f, b| before_rb.bit(f, b));
        self.matrix_o.apply_row(-1, &before_rb.field_values());

        let actor_with_reason = format!("{}:{}", actor, reason);
        self.append_audit(stamp, "expunge", row_id, Some(before), after,
                           Some(lattice_anchor), lattice_anchor, &actor_with_reason);

        // Telemetry — off-path cost: single AtomicBool::load(Acquire) + branch.
        emit_verb_expunge_count(ts);

        Ok(())
    }

    // ============================================================
    // § 10.6 — recall (read-only)
    // ============================================================

    /// `ts`: Caller-supplied epoch seconds. Used only for telemetry tagging.
    /// SubstrateLib never reads a clock internally.
    pub fn recall<F>(&self, predicate: F, as_of: Option<HLC>, ts: f64) -> Vec<&Row>
    where
        F: Fn(&Row) -> bool,
    {
        let result: Vec<&Row> = if let Some(cutoff) = as_of {
            let mut visible: std::collections::HashSet<RowId> =
                std::collections::HashSet::new();
            for e in &self.audit_events {
                if e.hlc <= cutoff {
                    visible.insert(e.row_id);
                }
            }
            self.rows
                .values()
                .filter(|r| visible.contains(&r.id) && predicate(r))
                .collect()
        } else {
            self.rows.values().filter(|r| predicate(r)).collect()
        };

        // Telemetry — off-path cost: single AtomicBool::load(Acquire) + branch.
        emit_verb_recall_count(result.len(), ts);

        result
    }

    // ============================================================
    // § 10.7 — propose
    // ============================================================

    pub fn propose(
        &mut self,
        adjective_bitmap: i64,
        operational_bitmap: i64,
        provenance_bitmap: i64,
        lattice_anchor: LatticeAnchor,
        fingerprint: Fingerprint256,
        actor: &str,
        ts: f64,
    ) -> Result<RowId, SubstrateError> {
        self.capture(
            NounType::Proposal,
            adjective_bitmap,
            operational_bitmap,
            provenance_bitmap,
            lattice_anchor,
            fingerprint,
            None,
            None,
            actor,
            ts,
        )
    }

    // ============================================================
    // § 10.8 — associate
    // ============================================================

    pub fn associate(
        &mut self,
        _row_a: RowId,
        _row_b: RowId,
        _signal_sources_bitset: u16,
        _weight: f32,
        adjective_bitmap: i64,
        operational_bitmap: i64,
        provenance_bitmap: i64,
        lattice_anchor: LatticeAnchor,
        fingerprint: Fingerprint256,
        actor: &str,
        ts: f64,
    ) -> Result<RowId, SubstrateError> {
        // `_row_a`, `_row_b`, `_signal_sources_bitset`, and `_weight` are
        // accepted and discarded; `self.capture` receives none of them.
        // The Swift port discards the same four arguments.
        self.capture(
            NounType::Association,
            adjective_bitmap,
            operational_bitmap,
            provenance_bitmap,
            lattice_anchor,
            fingerprint,
            None,
            None,
            actor,
            ts,
        )
    }

    // ============================================================
    // § 10.9 — learn
    // ============================================================

    pub fn learn(
        &mut self,
        adjective_bitmap: i64,
        operational_bitmap: i64,
        provenance_bitmap: i64,
        lattice_anchor: LatticeAnchor,
        fingerprint: Fingerprint256,
        actor: &str,
        ts: f64,
    ) -> Result<RowId, SubstrateError> {
        self.capture(
            NounType::LearnedReference,
            adjective_bitmap,
            operational_bitmap,
            provenance_bitmap,
            lattice_anchor,
            fingerprint,
            None,
            None,
            actor,
            ts,
        )
    }

    // Internals

    /// Moves the clock to `stamp` and records the verb's audit event.
    /// Each mutating verb takes `stamp` from `self.hlc.advanced()` after its
    /// precondition checks and before its first write, so a refused stamp
    /// (`SubstrateError::CounterExhausted`) leaves the Substrate unchanged.
    fn append_audit(
        &mut self,
        stamp: HLC,
        verb: &str,
        row_id: RowId,
        before: Option<(i64, i64, i64)>,
        after: (i64, i64, i64),
        before_anchor: Option<LatticeAnchor>,
        after_anchor: LatticeAnchor,
        actor: &str,
    ) {
        self.hlc = stamp;
        let event_id = crate::audit_gate::content_id(
            self.estate_uuid, row_id, &self.hlc, verb, after, after_anchor);
        self.audit_events.push(AuditEvent {
            event_id,
            estate_uuid: self.estate_uuid,
            row_id,
            hlc: self.hlc,
            verb: verb.to_string(),
            before_bitmaps: before,
            after_bitmaps: after,
            before_lattice_anchor: before_anchor,
            after_lattice_anchor: after_anchor,
            actor: actor.to_string(),
            // `expunge` encodes reason into `actor_with_reason` in the
            // actor field; the dedicated `reason` field is left None.
            reason: None,
        });
    }
}
