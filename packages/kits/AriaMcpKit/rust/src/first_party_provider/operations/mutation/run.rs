//! `run`: one memory or tunnel mutation, with the caller it runs as.

use serde_json::{Map, Value};
use uuid::Uuid;

use crate::community_handler::FirstPartyRecallPolicy;
use crate::surface::MemoryMutationRequest;
use crate::v2::core_memory::{V2CoreMemoryService, V2MemoryDepth, V2MemoryGetRequest, V2MemoryOperationContext};
use crate::v2::caller_binding::V2CallerBinding;
use crate::v2::trusted_user::TrustedUser;

use crate::first_party_provider::call::Call;
use crate::first_party_provider::operations::{decode, CEILING, CORE_CEILING};

use super::is_user_decision;

pub(in crate::first_party_provider::operations) fn run(call: &Call<'_>, mut arguments: Map<String, Value>) -> Result<Value, String> {
    if call.name == "moot_move_memory" && !arguments.contains_key("wing") {
        if let Some(memory_id) = memory_id(&arguments) {
            let Some(wing) = stored_wing(call, memory_id) else {
                return Ok(call.refusal("mutation_unavailable", "The requested mutation is unavailable in the selected estate."));
            };
            arguments.insert("wing".to_owned(), Value::String(wing));
        }
    }
    let binding = caller_binding(call.name, &arguments, call.policy);
    let request = mutation_request(call.name, &arguments)?;
    crate::surface::execute_memory_mutation_under(
        request,
        &Value::Object(arguments),
        call.host.registry,
        binding,
        &call.meta,
        call.now_millis,
        call.host.posture,
        &call.session.recall_ledger,
        CEILING,
    )
    .map_err(|error| error.message)
}

fn mutation_request(name: &str, arguments: &Map<String, Value>) -> Result<MemoryMutationRequest, String> {
    use crate::v2::memory_mutations::{
        V2ConfirmMemoryRequest, V2EraseMemoryRequest, V2LinkMemoriesRequest, V2MoveMemoryRequest,
        V2ReviewTunnelRequest, V2UpdateMemoryRequest, V2WithdrawMemoryRequest,
    };
    Ok(match name {
        "moot_update_memory" => MemoryMutationRequest::Update(decode(arguments, V2UpdateMemoryRequest::decode)?),
        "moot_withdraw_memory" => MemoryMutationRequest::Withdraw(decode(arguments, V2WithdrawMemoryRequest::decode)?),
        "moot_erase_memory" => MemoryMutationRequest::Erase(decode(arguments, V2EraseMemoryRequest::decode)?),
        "moot_confirm_memory" => MemoryMutationRequest::Confirm(decode(arguments, V2ConfirmMemoryRequest::decode)?),
        "moot_move_memory" => MemoryMutationRequest::Move(decode(arguments, V2MoveMemoryRequest::decode)?),
        "moot_link_memories" => MemoryMutationRequest::Link(decode(arguments, V2LinkMemoriesRequest::decode)?),
        _ => MemoryMutationRequest::Review(decode(arguments, V2ReviewTunnelRequest::decode)?),
    })
}

/// The caller the mutation `name` with `arguments` runs as under `policy`
/// (ARIA_MCP_INTERFACE.md, Security boundaries for review, lenses, and memory
/// reads): a manager session at `NO_GRANT` acts as the user, the one place
/// production code issues a `TrustedUser`, on the user's decisions
/// (`is_user_decision`), and as the session's first-party identity, the
/// provider name, on every other mutation. Under any other policy every
/// mutation runs as the provider name: only a session not restricted in
/// recall is trusted as the user.
fn caller_binding(name: &str, arguments: &Map<String, Value>, policy: FirstPartyRecallPolicy) -> V2CallerBinding {
    if policy == FirstPartyRecallPolicy::NO_GRANT && is_user_decision(name, arguments) {
        V2CallerBinding::User(TrustedUser::issue())
    } else {
        V2CallerBinding::Named((*crate::first_party_provider::contract_identity::PROVIDER_NAME).to_owned())
    }
}

/// The `memory_id` argument when it is a string the shared decoder accepts
/// (hyphenated 8-4-4-4-12 only). On the provider lane `executor::execute`
/// validates first: the catalog requires exactly one of `id`/`memory_id` for
/// `moot_move_memory` and refuses any value that is not such a UUID string,
/// and `normalize_names` renames `id` to `memory_id`. There this is always
/// `Some`, so every move without a wing looks its wing up. `None` arises only
/// when `run` is called directly with other arguments: `run` then looks
/// nothing up and the move decoder reports the argument fault.
fn memory_id(arguments: &Map<String, Value>) -> Option<Uuid> {
    crate::v2::codec::decode_uuid(arguments.get("memory_id")?.as_str()?, "$.memory_id").ok()
}

/// The wing of the authorized memory `memory_id`, which a move without `wing`
/// keeps. `None` (no authorized record, or the read failed) ends in `run`'s
/// `mutation_unavailable` refusal.
fn stored_wing(call: &Call<'_>, memory_id: Uuid) -> Option<String> {
    let registry = call.host.registry;
    let context = V2MemoryOperationContext {
        estate_id: None,
        caller_identity: registry.server_identity.clone(),
        now_millis: call.now_millis,
        sensitivity_ceiling: Some(CORE_CEILING),
        grant_id: None,
    };
    let request = V2MemoryGetRequest { estate_id: None, memory_ids: vec![memory_id], depth: V2MemoryDepth::Full };
    crate::v2::estate_memory::EstateV2MemoryService::new(registry, call.host.posture)
        .get_memories(&context, &request)
        .ok()?
        .into_iter()
        .find_map(|memory| memory.placement)
        .map(|placement| placement.wing)
}
