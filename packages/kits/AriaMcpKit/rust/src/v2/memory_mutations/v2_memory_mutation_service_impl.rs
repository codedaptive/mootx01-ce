//! The seven mutation operations of `V2MemoryMutationService`.

use uuid::Uuid;

use super::{
    V2ConfirmMemoryRequest, V2EraseMemoryRequest, V2LinkMemoriesRequest, V2MemoryMutationAdmission,
    V2MemoryMutationAuthority, V2MemoryMutationError, V2MemoryMutationLower, V2MemoryMutationOperation,
    V2MemoryMutationOutcome, V2MemoryMutationResult, V2MemoryMutationService, V2MoveMemoryRequest,
    V2MutationResponsePayload, V2ReviewTunnelRequest, V2TunnelDecision, V2UpdateMemoryRequest, V2UpdateMutation,
    V2WithdrawMemoryRequest,
};

impl<A: V2MemoryMutationAuthority, L: V2MemoryMutationLower> V2MemoryMutationService<A, L> {
    pub fn update(&self, request: V2UpdateMemoryRequest) -> Result<V2MemoryMutationResult, V2MemoryMutationError> {
        let admitted = self.admit(V2MemoryMutationOperation::UpdateMemory, request.estate_id)?;
        let stored_id = match request.mutation {
            // Refused before the memory is resolved: acceptance is user-only
            // whatever the row is.
            V2UpdateMutation::Accept if !admitted.caller_binding.is_user() => {
                return Err(V2MemoryMutationError::UserOnlyAccept);
            }
            V2UpdateMutation::Confirm => crate::v2::resolve_confirmable::resolve_confirmable(&self.authority, &admitted, request.memory_id)?,
            _ => self.authority.resolve_memory(&admitted, request.memory_id)?,
        };
        self.lower.mutate(&admitted, &stored_id, &request.mutation, request.note.as_deref()).map_err(|e| e.into_service_error(request.mutation.wire_name()))?;
        // Capture the wire name before finish() so the payload carries the mutation
        // string that the declared output schema requires (`memory_id` + `mutation`).
        let mutation_wire = request.mutation.wire_name().to_owned();
        let mut result = self.finish(admitted, V2MemoryMutationOperation::UpdateMemory, V2MemoryMutationOutcome::Updated, Some(request.memory_id), None)?;
        result.payload = Some(V2MutationResponsePayload::Update { mutation: mutation_wire });
        Ok(result)
    }
    pub fn withdraw(&self, request: V2WithdrawMemoryRequest) -> Result<V2MemoryMutationResult, V2MemoryMutationError> {
        let admitted = self.admit(V2MemoryMutationOperation::WithdrawMemory, request.estate_id)?;
        let stored_id = self.authority.resolve_memory(&admitted, request.memory_id)?;
        self.lower.withdraw(&admitted, &stored_id, request.reason.as_deref()).map_err(|e| e.into_service_error("withdraw"))?;
        let mut result = self.finish(admitted, V2MemoryMutationOperation::WithdrawMemory, V2MemoryMutationOutcome::Withdrawn, Some(request.memory_id), None)?;
        // Declared schema: { memory_id }.
        result.payload = Some(V2MutationResponsePayload::Withdraw);
        Ok(result)
    }
    pub fn erase(&self, request: V2EraseMemoryRequest) -> Result<V2MemoryMutationResult, V2MemoryMutationError> {
        let admitted = self.admit(V2MemoryMutationOperation::EraseMemory, request.estate_id)?;
        // Identity only: a record above the caller's unlock is skipped and
        // counted by the storage tombstone, never refused here as not-found
        // (LOCUSKIT_SPEC § B-8c). An absent id is still NotFound.
        let stored_id = self.authority.resolve_memory_identity(&admitted, request.memory_id)?;
        let erased = self.lower.erase(&admitted, &stored_id, request.confirmation, request.reason.as_deref()).map_err(|e| e.into_service_error("erase"))?;
        // Zero tombstoned means the target itself was skipped:
        // `NothingTombstoned`. Otherwise a skip, like a refusal, makes the
        // tombstone partial. The counts ride in meta.
        let outcome = if erased.tombstoned_count == 0 {
            V2MemoryMutationOutcome::NothingTombstoned
        } else if erased.refused_sibling_ids.is_empty() && erased.skipped_above_unlock == 0
            && erased.skipped_not_exportable == 0
        {
            V2MemoryMutationOutcome::Tombstoned
        } else {
            V2MemoryMutationOutcome::TombstonedPartially
        };
        let mut result = self.finish(admitted, V2MemoryMutationOperation::EraseMemory, outcome, Some(request.memory_id), None)?;
        result.refused_sibling_ids = erased.refused_sibling_ids;
        result.skipped_above_unlock = erased.skipped_above_unlock;
        result.skipped_not_exportable = erased.skipped_not_exportable;
        result.tombstoned_count = erased.tombstoned_count;
        // Declared schema: { memory_id, outcome, refused_sibling_memory_ids }.
        // outcome and refused_sibling_ids are already on the result; the payload
        // variant signals the renderer to emit those three keys only.
        result.payload = Some(V2MutationResponsePayload::Erase);
        Ok(result)
    }
    pub fn confirm(&self, request: V2ConfirmMemoryRequest) -> Result<V2MemoryMutationResult, V2MemoryMutationError> {
        let admitted = self.admit(V2MemoryMutationOperation::ConfirmMemory, request.estate_id)?;
        let stored_id = crate::v2::resolve_confirmable::resolve_confirmable(&self.authority, &admitted, request.memory_id)?;
        self.lower.mutate(&admitted, &stored_id, &V2UpdateMutation::Confirm, None).map_err(|e| e.into_service_error("confirm"))?;
        let mut result = self.finish(admitted, V2MemoryMutationOperation::ConfirmMemory, V2MemoryMutationOutcome::Confirmed, Some(request.memory_id), None)?;
        // Declared schema: { memory_id, mutation } where mutation is const "confirm".
        result.payload = Some(V2MutationResponsePayload::Confirm);
        Ok(result)
    }
    pub fn move_memory(&self, request: V2MoveMemoryRequest) -> Result<V2MemoryMutationResult, V2MemoryMutationError> {
        let admitted = self.admit(V2MemoryMutationOperation::MoveMemory, request.estate_id)?;
        let stored_id = self.authority.resolve_memory(&admitted, request.memory_id)?;
        self.lower.move_memory(&admitted, &stored_id, &request.wing, &request.room).map_err(|e| e.into_service_error("move"))?;
        let mut result = self.finish(admitted, V2MemoryMutationOperation::MoveMemory, V2MemoryMutationOutcome::Moved, Some(request.memory_id), None)?;
        // Declared schema: { memory_id, placement } where placement is { wing, room }.
        // request.wing and request.room are borrowed by the lower call above but still
        // owned by request, so they can be moved into the payload here.
        result.payload = Some(V2MutationResponsePayload::Move { wing: request.wing, room: request.room });
        Ok(result)
    }
    pub fn link(&self, request: V2LinkMemoriesRequest) -> Result<V2MemoryMutationResult, V2MemoryMutationError> {
        let admitted = self.admit(V2MemoryMutationOperation::LinkMemories, request.estate_id)?;
        // Gate both endpoints through the sensitivity ceiling before writing any edge.
        // resolve_memory returns NotFound for absent and above-ceiling alike (oracle-closure).
        // The gate fires regardless of lifecycle: a proposed tunnel to a restricted
        // endpoint is refused exactly like an active one. The stored ids it returns
        // are what the tunnel's endpoint columns carry.
        let source_stored_id = self.authority.resolve_memory(&admitted, request.from_id)?;
        let target_stored_id = self.authority.resolve_memory(&admitted, request.to_id)?;
        // Capture link payload fields before the lower call borrows request.
        let from_id = request.from_id;
        let to_id = request.to_id;
        let kind = request.relationship.clone();
        let proposed = request.proposed;
        let tunnel_id = self.lower.link(&admitted, &request, &source_stored_id, &target_stored_id).map_err(|e| e.into_service_error("link"))?;
        let mut result = self.finish(admitted, V2MemoryMutationOperation::LinkMemories, V2MemoryMutationOutcome::Linked, None, Some(tunnel_id))?;
        // Declared schema: { tunnel_id, from_id, to_id, kind, lifecycle }.
        // lifecycle mirrors the written tunnel state: "proposed" when proposed=true,
        // "active" otherwise.
        result.payload = Some(V2MutationResponsePayload::Link {
            from_id,
            to_id,
            kind,
            lifecycle: if proposed { "proposed".to_owned() } else { "active".to_owned() },
        });
        Ok(result)
    }
    pub fn review(&self, request: V2ReviewTunnelRequest) -> Result<V2MemoryMutationResult, V2MemoryMutationError> {
        let admitted = self.admit(V2MemoryMutationOperation::ReviewTunnel, request.estate_id)?;
        if matches!(request.decision, V2TunnelDecision::Accept) && !admitted.caller_binding.is_user() {
            return Err(V2MemoryMutationError::UserOnlyActivation);
        }
        let tunnel_review = self.lower.review(&admitted, request.tunnel_id, request.decision, request.note.as_deref(), &admitted.caller_binding).map_err(|e| e.into_service_error("review"))?;
        let outcome = match request.decision {
            V2TunnelDecision::Accept => V2MemoryMutationOutcome::TunnelAccepted,
            V2TunnelDecision::Endorse => V2MemoryMutationOutcome::TunnelEndorsed,
            V2TunnelDecision::Reject => V2MemoryMutationOutcome::TunnelRejected,
        };
        let mut result = self.finish(admitted, V2MemoryMutationOperation::ReviewTunnel, outcome, None, Some(request.tunnel_id))?;
        result.tunnel_review = Some(tunnel_review);
        Ok(result)
    }
    fn admit(&self, operation: V2MemoryMutationOperation, estate_id: Option<Uuid>) -> Result<V2MemoryMutationAdmission, V2MemoryMutationError> { self.authority.admit(operation, estate_id).map_err(|_| V2MemoryMutationError::AdmissionRefused) }
    fn finish(&self, admission: V2MemoryMutationAdmission, operation: V2MemoryMutationOperation, outcome: V2MemoryMutationOutcome, memory_id: Option<Uuid>, tunnel_id: Option<Uuid>) -> Result<V2MemoryMutationResult, V2MemoryMutationError> {
        self.authority.revalidate(&admission).map_err(|_| V2MemoryMutationError::OutcomeUnverified(operation))?;
        // refused_sibling_ids and the three erase counts are set by the caller for
        // erase operations; all other operations carry an empty vec and zeros.  payload is set by each service method
        // after finish() returns so each operation carries its schema-declared keys.
        Ok(V2MemoryMutationResult { operation, outcome, memory_id, tunnel_id, tunnel_review: None, refused_sibling_ids: Vec::new(), skipped_above_unlock: 0, skipped_not_exportable: 0, tombstoned_count: 0, payload: None })
    }
}
