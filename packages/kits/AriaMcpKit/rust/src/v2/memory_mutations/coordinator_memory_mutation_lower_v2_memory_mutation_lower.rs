//! The `V2MemoryMutationLower` impl for `CoordinatorMemoryMutationLower`, with
//! the relationship-to-tunnel-kind map only its `link` uses. Over 150 lines:
//! the impl is one trait impl block, which Rust cannot spread across files,
//! and splitting its methods would change the code.

use genius_locus_kit::{VerbDispatchError, VerbError};
use locus_kit::{
    frames::TunnelCaptureFrame,
    tunnel_operational::{TunnelKind, TunnelLifecycle, TunnelOriginClass},
};
use uuid::Uuid;

use super::{
    CoordinatorMemoryMutationLower, V2EraseLowerOutcome, V2LinkMemoriesRequest, V2LowerFailure,
    V2MemoryMutationAdmission, V2MemoryMutationLower, V2TunnelDecision, V2TunnelReviewReceipt, V2UpdateMutation,
};

impl V2MemoryMutationLower for CoordinatorMemoryMutationLower {
    fn mutate(&self, admission: &V2MemoryMutationAdmission, stored_id: &str, mutation: &V2UpdateMutation, note: Option<&str>) -> Result<(), V2LowerFailure> {
        self.coordinator.lock().map_err(|_| V2LowerFailure::opaque())?.mutate_at(&admission.estate_handle, stored_id, mutation.lower(), note, admission.now_millis).map_err(|error| match error {
            VerbDispatchError::Verb(error) => V2LowerFailure::from_verb_error(error),
            other => V2LowerFailure::from_error(other),
        })
    }
    fn withdraw(&self, admission: &V2MemoryMutationAdmission, stored_id: &str, reason: Option<&str>) -> Result<(), V2LowerFailure> {
        self.coordinator.lock().map_err(|_| V2LowerFailure::opaque())?.withdraw(&admission.estate_handle, stored_id, reason, admission.now_millis).map_err(V2LowerFailure::from_error)
    }
    fn erase(&self, admission: &V2MemoryMutationAdmission, stored_id: &str, confirmation: bool, reason: Option<&str>) -> Result<V2EraseLowerOutcome, V2LowerFailure> {
        // The caller's unlock goes down to the storage tombstone, which reads
        // each record's tier, read up, inside its own transaction
        // (LOCUSKIT_SPEC § B-8c).
        // The Rust ARIA door has no exportable-only setting, so it passes no
        // exportable-only posture: `false`.
        let outcome = self.coordinator.lock().map_err(|_| V2LowerFailure::opaque())?.expunge(&admission.estate_handle, stored_id, reason.unwrap_or(""), confirmation, admission.now_millis, admission.maximum_sensitivity, false).map_err(|error| match error {
                // S-3 protects the row: GLK hands the
                // refusal over as a type, so nothing here reads its text.
                VerbDispatchError::Verb(VerbError::EverAcceptedRefused { .. }) => V2LowerFailure::ever_accepted_refused(),
                other => V2LowerFailure::from_error(other),
            })?;
        // Lowercase the ids at the lower boundary so every upstream layer
        // receives a normalized form without re-normalizing.
        Ok(V2EraseLowerOutcome {
            refused_sibling_ids: outcome.refused_sibling_ids.iter().map(|s| s.to_lowercase()).collect(),
            skipped_above_unlock: outcome.skipped_above_unlock,
            skipped_not_exportable: outcome.skipped_not_exportable,
            tombstoned_count: outcome.tombstoned_count,
        })
    }
    fn move_memory(&self, admission: &V2MemoryMutationAdmission, stored_id: &str, wing: &str, room: &str) -> Result<(), V2LowerFailure> {
        self.coordinator.lock().map_err(|_| V2LowerFailure::opaque())?.reanchor_at(&admission.estate_handle, stored_id, Some(room), Some(wing), None, admission.now_millis).map_err(V2LowerFailure::from_error)
    }
    fn link(&self, admission: &V2MemoryMutationAdmission, request: &V2LinkMemoriesRequest, source_stored_id: &str, target_stored_id: &str) -> Result<Uuid, V2LowerFailure> {
        // The current authoritative tunnel frame has no confidence/evidence
        // columns. Refuse rather than claim a successful link that discarded
        // caller-provided assertion metadata.
        if request.confidence.is_some() || request.evidence.is_some() { return Err(V2LowerFailure::opaque()); }
        let coordinator = self.coordinator.lock().map_err(|_| V2LowerFailure::opaque())?;
        let estate = coordinator.estate_for(&admission.estate_handle).map_err(|_| V2LowerFailure::opaque())?;
        let source = estate.drawer_by_id(source_stored_id).map_err(|_| V2LowerFailure::opaque())?.ok_or_else(V2LowerFailure::opaque)?;
        let target = estate.drawer_by_id(target_stored_id).map_err(|_| V2LowerFailure::opaque())?.ok_or_else(V2LowerFailure::opaque)?;
        let names = coordinator.try_resolve_drawer_node_names(&admission.estate_handle, &[source.parent_node_id.clone(), target.parent_node_id.clone()]).map_err(V2LowerFailure::from_error)?;
        let (source_wing, source_room) = names.get(&source.parent_node_id).cloned().ok_or_else(V2LowerFailure::opaque)?;
        let (target_wing, target_room) = names.get(&target.parent_node_id).cloned().ok_or_else(V2LowerFailure::opaque)?;
        let mut frame = TunnelCaptureFrame::new(source_wing, source_room, target_wing, target_room, &request.relationship, admission.caller_binding.audit_name());
        // The endpoint columns carry each drawer's id as stored, so the
        // tunnel names the rows the store holds in either port's spelling.
        frame.source_drawer_id = Some(source.id.clone());
        frame.target_drawer_id = Some(target.id.clone());
        frame.kind = relationship_kind(&request.relationship);
        frame.origin_class = TunnelOriginClass::Derived;
        // Carry the proposed flag through to the tunnel frame so the stored row
        // reflects the correct lifecycle. Proposed tunnels await user adjudication
        // via moot_review_tunnel; absent or false means Active (the default).
        if request.proposed { frame.lifecycle = TunnelLifecycle::Proposed; }
        // The direct estate remains the read authority above, but creation
        // must cross the typed GLK verb so a quiesced/stale selected handle
        // cannot file a tunnel after admission.
        let tunnel = coordinator
            .capture_tunnel(&admission.estate_handle, frame, admission.now_millis)
            .map_err(V2LowerFailure::from_error)?;
        Uuid::parse_str(&tunnel.id).map_err(|_| V2LowerFailure::opaque())
    }
    fn review(&self, admission: &V2MemoryMutationAdmission, tunnel_id: Uuid, decision: V2TunnelDecision, note: Option<&str>, reviewer: &crate::v2::caller_binding::V2CallerBinding) -> Result<V2TunnelReviewReceipt, V2LowerFailure> {
        let coordinator = self.coordinator.lock().map_err(|_| V2LowerFailure::opaque())?;
        let estate = coordinator.estate_for(&admission.estate_handle).map_err(|_| V2LowerFailure::opaque())?;
        let stored = locus_kit::id_binding::id_spellings(&tunnel_id)
            .into_iter()
            .find_map(|candidate| estate.get_tunnel(&candidate).ok().flatten())
            .ok_or_else(V2LowerFailure::opaque)?;
        // Two-part tunnel sensitivity gate (mirrors visible_tunnels):
        // Part 1: refuse when the tunnel's own sensitivity exceeds the ceiling.
        if stored.adjective_sensitivity().raw_value() > admission.maximum_sensitivity.raw_value() {
            return Err(V2LowerFailure::opaque());
        }
        // Part 2: every named endpoint must resolve, in any spelling of its
        // id, to a drawer within the ceiling. An endpoint that names no
        // drawer, whose read fails, or whose drawer is above the ceiling is
        // refused with the same opaque failure, so a missing memory and a
        // withheld one are indistinguishable (ARIA_MCP_SPEC.md § 12.4, the
        // mutation-gate invariant, where a link gates both endpoints). A nil endpoint id
        // (room-level connection) has no drawer to check.
        for endpoint_id in [stored.source_drawer_id.as_deref(), stored.target_drawer_id.as_deref()].into_iter().flatten() {
            let drawer = crate::v2::knowledge_journal::drawer_in_any_spelling(estate, endpoint_id)
                .map_err(|_| V2LowerFailure::opaque())?
                .ok_or_else(V2LowerFailure::opaque)?;
            if drawer.adjective_sensitivity().raw_value() > admission.maximum_sensitivity.raw_value() {
                return Err(V2LowerFailure::opaque());
            }
        }
        match decision {
            V2TunnelDecision::Endorse => {
                use genius_locus_kit::brain::conflict_projection_sweep::rejection_tier_of_label;
                use genius_locus_kit::brain::tiered_contradiction_search::ContradictionTier;
                let lens = match rejection_tier_of_label(&stored.label) {
                    Some(1) => ContradictionTier::TypedProven,
                    Some(2) => ContradictionTier::LexicalStructural,
                    _ => ContradictionTier::LexicalValue,
                };
                let (new_endorser, distinct_endorsers, contested) = coordinator
                    .endorse_tunnel(&admission.estate_handle, &stored.id, reviewer.audit_name(), lens, admission.now_millis)
                    .map_err(V2LowerFailure::from_error)?;
                Ok(V2TunnelReviewReceipt::Endorsed { new_endorser, distinct_endorsers, contested })
            }
            // A rejection from any caller but the user (a model, the public
            // lane whatever its server identity spells) is an objection, not a
            // verdict.  It withdraws only when no model endorsement stands;
            // otherwise the tunnel stays `.proposed` and is marked contested so
            // the user sees a disputed proposal rather than a silently buried
            // one.  Routing this through respond_to_tunnel would give a machine
            // the permanence of a user rejection, whose pairs are never
            // re-proposed.
            V2TunnelDecision::Reject if !reviewer.is_user() => {
                use genius_locus_kit::brain::conflict_projection_sweep::rejection_tier_of_label;
                use genius_locus_kit::brain::tiered_contradiction_search::ContradictionTier;
                let lens = match rejection_tier_of_label(&stored.label) {
                    Some(1) => ContradictionTier::TypedProven,
                    Some(2) => ContradictionTier::LexicalStructural,
                    _ => ContradictionTier::LexicalValue,
                };
                let (withdrawn, contested) = coordinator
                    .object_to_tunnel(&admission.estate_handle, &stored.id, reviewer.audit_name(), lens, admission.now_millis)
                    .map_err(V2LowerFailure::from_error)?;
                // is_objection=true: a rejection from a caller that is not
                // the user, routed to object_to_tunnel, confirmed as an
                // objection.
                Ok(V2TunnelReviewReceipt::Settled { withdrawn, contested, is_objection: true })
            }
            // User verdicts only: the service refuses an `accept` from any
            // other caller before this call, and a user `reject` withdraws
            // permanently.
            V2TunnelDecision::Accept | V2TunnelDecision::Reject => {
                coordinator
                    .settle_tunnel(
                        &admission.estate_handle,
                        &stored.id,
                        matches!(decision, V2TunnelDecision::Accept),
                        admission.caller_binding.audit_name(),
                        note,
                        admission.now_millis,
                    )
                    .map_err(V2LowerFailure::from_error)?;
                // is_objection=false: a user verdict (settle_tunnel),
                // confirmed as a review.
                Ok(V2TunnelReviewReceipt::Settled {
                    withdrawn: matches!(decision, V2TunnelDecision::Reject),
                    contested: false,
                    is_objection: false,
                })
            }
        }
    }
}

fn relationship_kind(value: &str) -> TunnelKind {
    match value {
        "precedes" | "blocks" => TunnelKind::Blocks,
        "contradicts" => TunnelKind::Contradicts,
        "supports" | "validates" => TunnelKind::Validates,
        "refines" | "elaborates" => TunnelKind::Elaborates,
        "exemplifies" | "covers" => TunnelKind::Covers,
        "extends" | "derives_from" => TunnelKind::DerivesFrom,
        "supersedes" => TunnelKind::Supersedes,
        "responds_to" => TunnelKind::RespondsTo,
        _ => TunnelKind::References,
    }
}
