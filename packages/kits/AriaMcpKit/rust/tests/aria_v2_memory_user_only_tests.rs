// codechi:test rit
use std::sync::{Arc, Mutex};

use aria_mcp::v2::caller_binding::V2CallerBinding;
use aria_mcp::v2::memory_mutations::*;
use aria_mcp::v2::trusted_user::TrustedUser;
use genius_locus_kit::EstateHandle;
use locus_kit::adjectives::AdjectiveSensitivity;
use uuid::Uuid;

#[derive(Default)]
struct Authority {
    /// The caller every admission runs as; `None` is the agent `caller-a`.
    binding: Option<V2CallerBinding>,
    resolves: Arc<Mutex<usize>>,
    proposal_resolves: Arc<Mutex<usize>>,
    is_proposal: bool,
    not_found: bool,
}

impl V2MemoryMutationAuthority for Authority {
    fn admit(&self, _: V2MemoryMutationOperation, _: Option<Uuid>) -> Result<V2MemoryMutationAdmission, ()> {
        Ok(V2MemoryMutationAdmission {
            estate_id: Uuid::nil(),
            estate_handle: EstateHandle::new([1; 16], 0, 0).unwrap(),
            caller_binding: self.binding.clone().unwrap_or_else(agent),
            now_millis: 100,
            authorization_generation: "generation".to_owned(),
            maximum_sensitivity: AdjectiveSensitivity::Elevated,
        })
    }
    fn revalidate(&self, _: &V2MemoryMutationAdmission) -> Result<(), ()> { Ok(()) }
    fn resolve_memory(&self, _: &V2MemoryMutationAdmission, _: Uuid) -> Result<String, V2MemoryMutationError> {
        *self.resolves.lock().unwrap() += 1;
        Ok("stored-id".to_owned())
    }
    fn resolve_memory_with_proposal(&self, _: &V2MemoryMutationAdmission, _: Uuid) -> Result<V2ResolvedMemory, V2MemoryMutationError> {
        *self.proposal_resolves.lock().unwrap() += 1;
        if self.not_found { return Err(V2MemoryMutationError::NotFound); }
        Ok(V2ResolvedMemory { stored_id: "stored-id".to_owned(), is_proposal: self.is_proposal })
    }
    fn resolve_memory_identity(&self, _: &V2MemoryMutationAdmission, _: Uuid) -> Result<String, V2MemoryMutationError> {
        panic!("unexpected identity resolution")
    }
}

struct Lower(Arc<Mutex<Vec<(String, V2UpdateMutation)>>>);
impl V2MemoryMutationLower for Lower {
    fn mutate(&self, _: &V2MemoryMutationAdmission, id: &str, mutation: &V2UpdateMutation, _: Option<&str>) -> Result<(), V2LowerFailure> {
        self.0.lock().unwrap().push((id.to_owned(), mutation.clone()));
        Ok(())
    }
    fn withdraw(&self, _: &V2MemoryMutationAdmission, _: &str, _: Option<&str>) -> Result<(), V2LowerFailure> { panic!("unexpected withdraw") }
    fn erase(&self, _: &V2MemoryMutationAdmission, _: &str, _: bool, _: Option<&str>) -> Result<V2EraseLowerOutcome, V2LowerFailure> { panic!("unexpected erase") }
    fn move_memory(&self, _: &V2MemoryMutationAdmission, _: &str, _: &str, _: &str) -> Result<(), V2LowerFailure> { panic!("unexpected move") }
    fn link(&self, _: &V2MemoryMutationAdmission, _: &V2LinkMemoriesRequest, _: &str, _: &str) -> Result<Uuid, V2LowerFailure> { panic!("unexpected link") }
    fn review(&self, _: &V2MemoryMutationAdmission, _: Uuid, _: V2TunnelDecision, _: Option<&str>, _: &V2CallerBinding) -> Result<V2TunnelReviewReceipt, V2LowerFailure> { panic!("unexpected review") }
}

fn agent() -> V2CallerBinding { V2CallerBinding::Named("caller-a".to_owned()) }
fn user() -> V2CallerBinding { V2CallerBinding::User(TrustedUser::for_testing()) }

fn update(mutation: V2UpdateMutation) -> V2UpdateMemoryRequest {
    V2UpdateMemoryRequest { memory_id: Uuid::nil(), mutation, note: None, estate_id: None }
}

#[test]
fn agent_accept_is_refused_before_resolution_and_mutation() {
    let resolves = Arc::new(Mutex::new(0));
    let calls = Arc::new(Mutex::new(Vec::new()));
    let proposal_resolves = Arc::new(Mutex::new(0));
    let service = V2MemoryMutationService::new(Authority { binding: Some(agent()), resolves: resolves.clone(), proposal_resolves: proposal_resolves.clone(), ..Authority::default() }, Lower(calls.clone()));
    let result = service.update(update(V2UpdateMutation::Accept));
    assert!(matches!(result, Err(V2MemoryMutationError::UserOnlyAccept)));
    assert_eq!(*resolves.lock().unwrap(), 0);
    assert_eq!(*proposal_resolves.lock().unwrap(), 0);
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn user_accept_resolves_and_reaches_lower() {
    let resolves = Arc::new(Mutex::new(0));
    let calls = Arc::new(Mutex::new(Vec::new()));
    let proposal_resolves = Arc::new(Mutex::new(0));
    let service = V2MemoryMutationService::new(Authority { binding: Some(user()), resolves: resolves.clone(), proposal_resolves: proposal_resolves.clone(), ..Authority::default() }, Lower(calls.clone()));
    assert!(service.update(update(V2UpdateMutation::Accept)).is_ok());
    assert_eq!(*resolves.lock().unwrap(), 1);
    assert_eq!(*proposal_resolves.lock().unwrap(), 0);
    assert_eq!(*calls.lock().unwrap(), [("stored-id".to_owned(), V2UpdateMutation::Accept)]);
}

#[test]
fn agent_reject_still_reaches_lower() {
    let resolves = Arc::new(Mutex::new(0));
    let calls = Arc::new(Mutex::new(Vec::new()));
    let service = V2MemoryMutationService::new(Authority { binding: Some(agent()), resolves: resolves.clone(), ..Authority::default() }, Lower(calls.clone()));
    assert!(service.update(update(V2UpdateMutation::Reject)).is_ok());
    assert_eq!(*resolves.lock().unwrap(), 1);
    assert_eq!(*calls.lock().unwrap(), [("stored-id".to_owned(), V2UpdateMutation::Reject)]);
}

fn check_confirm(binding: V2CallerBinding, is_proposal: bool, not_found: bool, direct: bool, expected: Option<V2MemoryMutationError>) {
    let resolves = Arc::new(Mutex::new(0));
    let proposal_resolves = Arc::new(Mutex::new(0));
    let calls = Arc::new(Mutex::new(Vec::new()));
    let service = V2MemoryMutationService::new(Authority {
        binding: Some(binding), is_proposal, not_found, resolves: resolves.clone(), proposal_resolves: proposal_resolves.clone(),
    }, Lower(calls.clone()));
    let result = if direct {
        service.confirm(V2ConfirmMemoryRequest { memory_id: Uuid::nil(), estate_id: None })
    } else {
        service.update(update(V2UpdateMutation::Confirm))
    };
    match expected {
        Some(error) => {
            assert_eq!(result.unwrap_err(), error);
            assert!(calls.lock().unwrap().is_empty());
        }
        None => {
            assert!(result.is_ok());
            assert_eq!(*calls.lock().unwrap(), [("stored-id".to_owned(), V2UpdateMutation::Confirm)]);
        }
    }
    assert_eq!(*resolves.lock().unwrap(), 0);
    assert_eq!(*proposal_resolves.lock().unwrap(), 1);
}

#[test]
fn update_confirm_agent_proposal_is_refused() {
    check_confirm(agent(), true, false, false, Some(V2MemoryMutationError::UserOnlyConfirm));
}
#[test]
fn confirm_agent_proposal_is_refused() {
    check_confirm(agent(), true, false, true, Some(V2MemoryMutationError::UserOnlyConfirm));
}
#[test]
fn update_confirm_agent_non_proposal_reaches_lower() {
    check_confirm(agent(), false, false, false, None);
}
#[test]
fn confirm_agent_non_proposal_reaches_lower() {
    check_confirm(agent(), false, false, true, None);
}
#[test]
fn update_confirm_user_proposal_reaches_lower() {
    check_confirm(user(), true, false, false, None);
}
#[test]
fn confirm_user_proposal_reaches_lower() {
    check_confirm(user(), true, false, true, None);
}
#[test]
fn update_confirm_missing_or_above_ceiling_is_not_found() {
    check_confirm(agent(), true, true, false, Some(V2MemoryMutationError::NotFound));
}
#[test]
fn confirm_missing_or_above_ceiling_is_not_found() {
    check_confirm(agent(), true, true, true, Some(V2MemoryMutationError::NotFound));
}

#[test]
fn agent_reject_does_not_consult_proposal() {
    let resolves = Arc::new(Mutex::new(0));
    let proposal_resolves = Arc::new(Mutex::new(0));
    let calls = Arc::new(Mutex::new(Vec::new()));
    let service = V2MemoryMutationService::new(Authority {
        binding: Some(agent()), is_proposal: true, resolves: resolves.clone(), proposal_resolves: proposal_resolves.clone(),
        ..Authority::default()
    }, Lower(calls.clone()));
    assert!(service.update(update(V2UpdateMutation::Reject)).is_ok());
    assert_eq!(*resolves.lock().unwrap(), 1);
    assert_eq!(*proposal_resolves.lock().unwrap(), 0);
    assert_eq!(*calls.lock().unwrap(), [("stored-id".to_owned(), V2UpdateMutation::Reject)]);
}
