//! Shared setup for the memory mutation tests: fixed ids, the argument
//! builder, and the recording `Authority` and `Lower` the service runs over.

use std::{collections::BTreeMap, sync::{Arc, Mutex}};

use genius_locus_kit::{EstateHandle, VerbError};
use serving_lib::JsonValue;
use aria_mcp::v2::caller_binding::V2CallerBinding;
use aria_mcp::v2::memory_mutations::*;
use uuid::Uuid;

pub(super) const ESTATE: &str = "11111111-1111-4111-8111-111111111111";
pub(super) const MEMORY: &str = "22222222-2222-4222-8222-222222222222";
pub(super) const TUNNEL: &str = "33333333-3333-4333-8333-333333333333";

pub(super) fn uuid(value: &str) -> Uuid { Uuid::parse_str(value).unwrap() }
pub(super) fn arguments(entries: impl IntoIterator<Item = (&'static str, JsonValue)>) -> JsonValue {
    JsonValue::Object(entries.into_iter().map(|(key, value)| (key.to_owned(), value)).collect::<BTreeMap<_, _>>())
}

#[derive(Default)]
pub(super) struct Authority { pub(super) calls: Mutex<Vec<V2MemoryMutationOperation>>, pub(super) fail_revalidate: bool, pub(super) caller_binding: Option<V2CallerBinding> }
impl V2MemoryMutationAuthority for Authority {
    fn admit(&self, operation: V2MemoryMutationOperation, requested: Option<Uuid>) -> Result<V2MemoryMutationAdmission, ()> {
        assert!(requested.is_none() || requested == Some(uuid(ESTATE)));
        self.calls.lock().unwrap().push(operation);
        Ok(V2MemoryMutationAdmission {
            estate_id: uuid(ESTATE), estate_handle: EstateHandle::new([1; 16], 0, 0).unwrap(),
            caller_binding: self.caller_binding.clone().unwrap_or_else(|| V2CallerBinding::Named("caller-a".to_owned())), now_millis: 100, authorization_generation: "g1".to_owned(),
            maximum_sensitivity: locus_kit::adjectives::AdjectiveSensitivity::Elevated,
        })
    }
    fn revalidate(&self, _: &V2MemoryMutationAdmission) -> Result<(), ()> { if self.fail_revalidate { Err(()) } else { Ok(()) } }
    fn resolve_memory(&self, _: &V2MemoryMutationAdmission, memory_id: Uuid) -> Result<String, V2MemoryMutationError> { Ok(memory_id.to_string()) }
    fn resolve_memory_with_proposal(&self, _: &V2MemoryMutationAdmission, memory_id: Uuid) -> Result<V2ResolvedMemory, V2MemoryMutationError> {
        Ok(V2ResolvedMemory { stored_id: memory_id.to_string(), is_proposal: false })
    }
    fn resolve_memory_identity(&self, _: &V2MemoryMutationAdmission, memory_id: Uuid) -> Result<String, V2MemoryMutationError> { Ok(memory_id.to_string()) }
}

pub(super) struct Lower {
    pub(super) calls: Arc<Mutex<Vec<&'static str>>>,
    pub(super) updates: Arc<Mutex<Vec<(V2UpdateMutation, Option<String>)>>>,
    /// IDs to return as refused siblings on erase. Empty vec → full tombstone
    /// (Tombstoned outcome); non-empty → partial (TombstonedPartially outcome).
    pub(super) refused_ids: Vec<String>,
    /// Records the erase reports as skipped above the caller's unlock.
    pub(super) skipped: usize,
    /// Records the erase reports as skipped as not public (exportable-only).
    pub(super) not_exportable: usize,
    /// Records the erase reports as tombstoned.
    pub(super) tombstoned: usize,
    /// When set, `mutate` injects this typed `VerbError` through
    /// `V2LowerFailure::from_verb_error`.
    pub(super) fail_mutate: Option<VerbError>,
}
impl Default for Lower {
    fn default() -> Self { Self { calls: Arc::new(Mutex::new(Vec::new())), updates: Arc::new(Mutex::new(Vec::new())), refused_ids: Vec::new(), skipped: 0, not_exportable: 0, tombstoned: 1, fail_mutate: None } }
}
impl V2MemoryMutationLower for Lower {
    fn mutate(&self, _: &V2MemoryMutationAdmission, _: &str, mutation: &V2UpdateMutation, note: Option<&str>) -> Result<(), V2LowerFailure> {
        self.calls.lock().unwrap().push("mutate");
        self.updates.lock().unwrap().push((mutation.clone(), note.map(str::to_owned)));
        match &self.fail_mutate {
            Some(error) => Err(V2LowerFailure::from_verb_error(error.clone())),
            None => Ok(()),
        }
    }
    fn withdraw(&self, _: &V2MemoryMutationAdmission, _: &str, _: Option<&str>) -> Result<(), V2LowerFailure> { self.calls.lock().unwrap().push("withdraw"); Ok(()) }
    fn erase(&self, _: &V2MemoryMutationAdmission, _: &str, _: bool, _: Option<&str>) -> Result<V2EraseLowerOutcome, V2LowerFailure> {
        self.calls.lock().unwrap().push("erase");
        Ok(V2EraseLowerOutcome { refused_sibling_ids: self.refused_ids.clone(), skipped_above_unlock: self.skipped, skipped_not_exportable: self.not_exportable, tombstoned_count: self.tombstoned })
    }
    fn move_memory(&self, _: &V2MemoryMutationAdmission, _: &str, _: &str, _: &str) -> Result<(), V2LowerFailure> { self.calls.lock().unwrap().push("move"); Ok(()) }
    fn link(&self, _: &V2MemoryMutationAdmission, _: &V2LinkMemoriesRequest, _: &str, _: &str) -> Result<Uuid, V2LowerFailure> { self.calls.lock().unwrap().push("link"); Ok(uuid(TUNNEL)) }
    fn review(&self, _: &V2MemoryMutationAdmission, _: Uuid, decision: V2TunnelDecision, _: Option<&str>, _: &V2CallerBinding) -> Result<V2TunnelReviewReceipt, V2LowerFailure> {
        self.calls.lock().unwrap().push("review");
        Ok(match decision {
            V2TunnelDecision::Endorse => V2TunnelReviewReceipt::Endorsed {
                new_endorser: true, distinct_endorsers: 1, contested: false,
            },
            // Mock uses is_objection=false; the lower-level discriminant is
            // irrelevant for the service-unit tests (they verify routing, not text).
            V2TunnelDecision::Accept | V2TunnelDecision::Reject => V2TunnelReviewReceipt::Settled {
                withdrawn: matches!(decision, V2TunnelDecision::Reject), contested: false,
                is_objection: false,
            },
        })
    }
}
