// One function (Estate::mutate_at) of about 390 lines; it stays whole under the small-files conversion's no-logic-change rule.

use crate::adjectives::State;
use crate::drawer_store::SUBJECT_PIPELINE_AI_V1;
use crate::error::LocusKitError;
use crate::estate::Estate;
use crate::frames::MutationKind;
use crate::provenance::Confirmation;
use substrate_kernel::bit_field;
use substrate_lib::row_state::RowVerb;

impl Estate {
    /// Mutate a row along one of its mutation axes per cookbook §7.8.3.
    ///
    /// `MutationKind::Confirm` moves the confirmation axis (provenance bits
    /// 18–23, cookbook §2.5) to `UserConfirmed` via
    /// `DrawerStore::mutate_provenance`. All state-axis kinds (Reject, Contest,
    /// Resolve, Accept, Supersede, Revive) route through
    /// `DrawerStore::mutate_state`, which validates against the canonical
    /// automaton (cookbook §9.2). Adjective-axis kinds (CorrectSensitivity,
    /// CorrectTrust, CorrectExportability) refuse every non-active drawer with
    /// `DisciplineViolation` before the gate, whatever the requested value.
    /// On an active drawer, naming the held value writes nothing; a changing
    /// correction recomposes `adjective_bitmap` and persists via
    /// `DrawerStore::mutate_adjective`, re-grading the drawer's facts in the same
    /// transaction (`crate::fact_source_regrade`). The gate's `RowVerb::Mutate`
    /// self-loops on Pending, Contested and Accepted serve identity refresh and
    /// other mutate writes, not adjective corrections.
    /// Guard conditions: Resolve requires current state == Contested; Accept
    /// requires trust Canonical, Derived or Proposed, the declared raws 3 to 5
    /// (S-1, LOCUSKIT_SPEC § 9, `accept`); Revive requires current state in Cluster B.
    ///
    /// `now` is epoch milliseconds: the store passes it straight to the audit
    /// event's HLC physical time (and, for `SetSubject`, the subject write).
    /// This verb reads no clock. It is the Rust twin of Swift's
    /// `Estate.mutate(..., now:)`.
    pub fn mutate_at(
        &self,
        row_id: &str,
        kind: MutationKind,
        payload: Option<&str>,
        now: i64,
    ) -> Result<(), LocusKitError> {
        match kind {
            MutationKind::Confirm => {
                let drawer = self.store.get_drawer(row_id)?.ok_or_else(|| {
                    LocusKitError::DrawerNotFound {
                        id: row_id.to_string(),
                    }
                })?;

                // Confirmation lives in provenance bits 18–23; write_field
                // clears that field and ORs in UserConfirmed, leaving the
                // other provenance axes intact.
                let new_provenance = bit_field::write_field(
                    Confirmation::UserConfirmed.raw_value(),
                    drawer.provenance,
                    18,
                    6,
                );

                let changed_by = self.changed_by_or_estate();

                self.store.mutate_provenance(
                    row_id,
                    new_provenance,
                    &changed_by,
                    Some("confirmed via Estate.mutate"),
                    now,
                )
            }
            MutationKind::Reject => {
                self.store.get_drawer(row_id)?.ok_or_else(|| LocusKitError::DrawerNotFound {
                    id: row_id.to_string(),
                })?;
                // Pending → reject → Rejected and Contested → reject → Rejected
                // per automaton §9.2. The automaton admits both source states via
                // the same verb, so a contested memory judged false is terminally
                // rejectable. The DrawerStore write gate consults SubstrateLib's
                // transition table and returns `InvalidContent(disciplineViolation)`
                // if the current state is anything else (e.g. Active, Accepted), so
                // no extra guard is needed here.
                let changed_by = self.changed_by_or_estate();
                self.store.mutate_state(
                    row_id,
                    State::Rejected,
                    RowVerb::Reject,
                    &changed_by,
                    Some(payload.unwrap_or("rejected via Estate.mutate")),
                    now,
                )
            }

            MutationKind::Contest => {
                self.store.get_drawer(row_id)?.ok_or_else(|| LocusKitError::DrawerNotFound {
                    id: row_id.to_string(),
                })?;
                // active/pending/accepted → contest → contested (cookbook §9.3).
                let changed_by = self.changed_by_or_estate();
                self.store.mutate_state(
                    row_id,
                    State::Contested,
                    RowVerb::Contest,
                    &changed_by,
                    Some(payload.unwrap_or("contested via Estate.mutate")),
                    now,
                )
            }

            MutationKind::Resolve => {
                let drawer = self.store.get_drawer(row_id)?.ok_or_else(|| {
                    LocusKitError::DrawerNotFound {
                        id: row_id.to_string(),
                    }
                })?;
                // Guard: resolve is only legal from Contested per automaton
                // (contested → resolveContest → active). Any other prior state
                // throws before touching the store.
                let state = State::from_raw(bit_field::extract_field(drawer.adjective_bitmap, 0, 6));
                if state != State::Contested {
                    return Err(LocusKitError::InvalidContent(format!(
                        "resolve: only valid from Contested (current: {state:?})"
                    )));
                }
                let changed_by = self.changed_by_or_estate();
                self.store.mutate_state(
                    row_id,
                    State::Active,
                    RowVerb::ResolveContest,
                    &changed_by,
                    Some(payload.unwrap_or("resolved via Estate.mutate")),
                    now,
                )
            }

            MutationKind::Accept => {
                let drawer = self.store.get_drawer(row_id)?.ok_or_else(|| {
                    LocusKitError::DrawerNotFound {
                        id: row_id.to_string(),
                    }
                })?;
                // S-1 pre-check (cookbook §9.5): accepted is for proposals, not
                // captures. Only trust raws 3 (Canonical), 4 (Derived) and 5
                // (Proposed) are admitted. Captures (0 to 2), Ambient (6, which
                // §2.6 keeps to active, superseded or decayed rows) and every
                // undeclared raw are refused with one message.
                //
                // The test reads the raw field, not the decoded `Trust`. An
                // undeclared raw decodes to `Trust::Ambient`, which orders above
                // Canonical under the derived `Ord`, so a comparison on the decoded
                // value would admit it. Raising this guard before the store call
                // gives a clearer diagnostic than the raw invariant message the
                // store emits (LOCUSKIT_SPEC § 9, `accept`).
                let trust_raw = bit_field::extract_field(drawer.adjective_bitmap, 18, 6);
                if !matches!(trust_raw, 3..=5) {
                    return Err(LocusKitError::InvalidContent(
                        "accept: S-1 requires trust canonical, derived or proposed (current trust is a capture, ambient or undeclared)"
                            .to_string(),
                    ));
                }
                // active → promote → accepted per automaton §9.2.
                let changed_by = self.changed_by_or_estate();
                self.store.mutate_state(
                    row_id,
                    State::Accepted,
                    RowVerb::Promote,
                    &changed_by,
                    Some(payload.unwrap_or("accepted via Estate.mutate")),
                    now,
                )
            }

            MutationKind::Supersede => {
                self.store.get_drawer(row_id)?.ok_or_else(|| LocusKitError::DrawerNotFound {
                    id: row_id.to_string(),
                })?;
                // active/contested/accepted → supersede → superseded (cookbook
                // §9.3; contested per LOCUSKIT_SPEC § 9, `supersede`, SubstrateLib 2.4.0). Pending
                // is refused by the lifecycle table.
                let changed_by = self.changed_by_or_estate();
                self.store.mutate_state(
                    row_id,
                    State::Superseded,
                    RowVerb::Supersede,
                    &changed_by,
                    Some(payload.unwrap_or("superseded via Estate.mutate")),
                    now,
                )
            }

            MutationKind::Revive => {
                let drawer = self.store.get_drawer(row_id)?.ok_or_else(|| {
                    LocusKitError::DrawerNotFound {
                        id: row_id.to_string(),
                    }
                })?;
                let state = State::from_raw(bit_field::extract_field(drawer.adjective_bitmap, 0, 6));
                // revive restores a terminal-but-recoverable row to active.
                // Legality is decided per source state (cookbook §9.3, §6.2):
                //
                //   Decayed   → Active   LEGAL (re-observation revives)
                //   Withdrawn → Active   LEGAL (unwithdraw an explicit retraction)
                //   Expired   → Active   LEGAL (TTL revive; no fresh TTL until a
                //                                later mutation sets one)
                //   Superseded→ Active   CONDITIONAL on the lineage rule below
                //   Active/Pending/Contested/Accepted   REFUSED (not historical —
                //                                a live row has nothing to revive)
                //   Rejected  → Active   REFUSED (a review verdict; the recovery
                //                                path is re-propose, not revive)
                //   Tombstoned→ Active   REFUSED (hard delete; content erased)
                //
                // Each refusal is a real domain rule surfaced as
                // `DisciplineViolation` naming the rule — never `NotSupported`.
                match state {
                    // Unconditionally recoverable Cluster-B states.
                    State::Decayed | State::Withdrawn | State::Expired => {}
                    State::Superseded => {
                        // Lineage rule (cookbook §6.2): a superseded row was
                        // replaced by a successor sharing its lineage_id. If
                        // that successor (or a later link) still lives — i.e.
                        // some row in this lineage is in Cluster A — reviving
                        // the predecessor would put TWO active rows at the same
                        // lineage head. That is a domain contradiction, so
                        // revive refuses and names the conflicting successor.
                        // When NO living successor remains (it was itself
                        // withdrawn/expired/decayed or tombstoned/expunged), the
                        // head is vacant and the predecessor may reclaim it.
                        if let Some(successor_id) = self.store.living_successor_in_lineage(
                            &drawer.lineage_id.to_string(),
                            row_id,
                        )? {
                            return Err(LocusKitError::DisciplineViolation {
                                from: state.raw_value(),
                                to: State::Active.raw_value(),
                                reason: format!(
                                    "revive: superseded row has a living successor \
                                     ({successor_id}) holding the lineage head; revive the \
                                     lineage head or withdraw/expunge the successor first"
                                ),
                            });
                        }
                    }
                    State::Active | State::Pending | State::Contested | State::Accepted => {
                        // Cluster A — already live; nothing to revive.
                        return Err(LocusKitError::DisciplineViolation {
                            from: state.raw_value(),
                            to: State::Active.raw_value(),
                            reason: format!(
                                "revive: row is already live ({state:?}); revive applies \
                                 only to historical Cluster-B states"
                            ),
                        });
                    }
                    State::Rejected => {
                        // Cluster C — a review verdict, not a recoverable
                        // historical state. Re-entry is via re-proposal.
                        return Err(LocusKitError::DisciplineViolation {
                            from: state.raw_value(),
                            to: State::Active.raw_value(),
                            reason: "revive: rejected rows are not revivable; a rejection \
                                     is a review verdict — re-propose the content instead"
                                .to_string(),
                        });
                    }
                    State::Tombstoned => {
                        // Cluster C terminal — content erased; row gone in every
                        // sense but the audit trail.
                        return Err(LocusKitError::DisciplineViolation {
                            from: state.raw_value(),
                            to: State::Active.raw_value(),
                            reason: "revive: tombstoned rows are unrecoverable; the \
                                     content blob has been expunged"
                                .to_string(),
                        });
                    }
                }
                // decayed/withdrawn/expired/superseded(head vacant) → active.
                // The automaton legalizes all four via Observe (re-observation
                // revives); the lineage contradiction for superseded was caught
                // above, so by here the transition is unconditionally legal.
                let changed_by = self.changed_by_or_estate();
                self.store.mutate_state(
                    row_id,
                    State::Active,
                    RowVerb::Observe,
                    &changed_by,
                    Some(payload.unwrap_or("revived via Estate.mutate")),
                    now,
                )
            }

            MutationKind::CorrectSensitivity(sensitivity) => {
                let drawer = self.store.get_drawer(row_id)?.ok_or_else(|| {
                    LocusKitError::DrawerNotFound {
                        id: row_id.to_string(),
                    }
                })?;
                Self::require_active_for_adjective_correction(drawer.adjective_bitmap)?;
                // Sensitivity lives in adjective_bitmap bits 6–11 (cookbook §2.3,
                // 6-bit scale-gapped field; raws 0/16/32/48 for the four tiers).
                // The correction guard refuses every non-active drawer with
                // DisciplineViolation before the gate. On active, naming the held
                // value writes nothing: no re-grade, audit event or sync change.
                // The gate's Pending/Contested/Accepted Mutate self-loops serve
                // identity refresh and other mutate writes, not corrections.
                if bit_field::extract_field(drawer.adjective_bitmap, 6, 6) == sensitivity.raw_value() {
                    return Ok(());
                }
                let new_adjective = bit_field::write_field(
                    sensitivity.raw_value(),
                    drawer.adjective_bitmap,
                    6,
                    6,
                );
                let changed_by = self.changed_by_or_estate();
                self.store.mutate_adjective(
                    row_id,
                    new_adjective,
                    &changed_by,
                    Some(payload.unwrap_or("sensitivity corrected via Estate.mutate")),
                    now,
                )
            }

            MutationKind::CorrectTrust(trust) => {
                let drawer = self.store.get_drawer(row_id)?.ok_or_else(|| {
                    LocusKitError::DrawerNotFound {
                        id: row_id.to_string(),
                    }
                })?;
                Self::require_active_for_adjective_correction(drawer.adjective_bitmap)?;
                // Trust lives in adjective_bitmap bits 18–23 (cookbook §2.3,
                // 6-bit gradient field; raws 0–6 for Verbatim through Ambient).
                // The correction guard refuses every non-active drawer with
                // DisciplineViolation before the gate. On active, naming the held
                // value writes nothing: no re-grade, audit event or sync change.
                // The gate's Pending/Contested/Accepted Mutate self-loops serve
                // identity refresh and other mutate writes, not corrections.
                if bit_field::extract_field(drawer.adjective_bitmap, 18, 6) == trust.raw_value() {
                    return Ok(());
                }
                let new_adjective = bit_field::write_field(
                    trust.raw_value(),
                    drawer.adjective_bitmap,
                    18,
                    6,
                );
                let changed_by = self.changed_by_or_estate();
                self.store.mutate_adjective(
                    row_id,
                    new_adjective,
                    &changed_by,
                    Some(payload.unwrap_or("trust corrected via Estate.mutate")),
                    now,
                )
            }

            MutationKind::CorrectExportability(exportability) => {
                let drawer = self.store.get_drawer(row_id)?.ok_or_else(|| {
                    LocusKitError::DrawerNotFound {
                        id: row_id.to_string(),
                    }
                })?;
                Self::require_active_for_adjective_correction(drawer.adjective_bitmap)?;
                // Exportability lives in adjective_bitmap bits 12–17 (cookbook §2.3,
                // 6-bit scale-gapped field; raw 0 = Private, raw 32 = Public).
                // write_field clears that 6-bit window and ORs in the new value,
                // preserving all other adjective axes (state, sensitivity, trust,
                // obligation flags). This is the write-side counterpart to the
                // existing `exportability()` accessor in drawer_operational/drawer_state_accessors.rs and the mutation
                // path that sets the exportability bit.
                // The correction guard refuses every non-active drawer with
                // DisciplineViolation before the gate. On active, naming the held
                // value writes nothing: no re-grade, audit event or sync change.
                // The gate's Pending/Contested/Accepted Mutate self-loops serve
                // identity refresh and other mutate writes, not corrections.
                if bit_field::extract_field(drawer.adjective_bitmap, 12, 6) == exportability.raw_value() {
                    return Ok(());
                }
                let new_adjective = bit_field::write_field(
                    exportability.raw_value(),
                    drawer.adjective_bitmap,
                    12,
                    6,
                );
                let changed_by = self.changed_by_or_estate();
                self.store.mutate_adjective(
                    row_id,
                    new_adjective,
                    &changed_by,
                    Some(payload.unwrap_or("exportability corrected via Estate.mutate")),
                    now,
                )
            }
            MutationKind::SetSubject(subject) => {
                if self.store.get_drawer(row_id)?.is_none() {
                    return Err(LocusKitError::DrawerNotFound {
                        id: row_id.to_string(),
                    });
                }
                // Correction write path for the subject trio (SPEC § 14).
                // No bitmap, no state transition, no container-fingerprint
                // rollup — the store verb writes the three columns and
                // seals the "setSubject" custody audit event in one
                // transaction, and enforces the 1–120-char contract (B-18). The caller's
                // `payload` is the audit note (reason), passed through verbatim — None
                // when the caller supplied none; no synthesized default, so the
                // audit row honestly records that no reason was given.
                // The producer at this boundary is the calling AI, so
                // the pipeline version is ai-v1.
                let changed_by = self.changed_by_or_estate();
                self.store
                    .set_subject_representation(
                        row_id,
                        &subject,
                        SUBJECT_PIPELINE_AI_V1,
                        now,
                        &changed_by,
                        payload,
                    )
                    .map(|_| ())
            }
        }
    }
}
