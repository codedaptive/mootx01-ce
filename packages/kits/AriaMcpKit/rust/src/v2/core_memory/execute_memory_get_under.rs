//! `execute_memory_get_under`: `moot_memory_get` under the sensitivity
//! ceiling a [`V2CeilingSource`] gives.

use context_distill_lib::complete_content::ReferenceExpansionLimits;
use serde::Serialize;
use serde_json::Value;

use serving_lib::JSONRPCError;
use crate::v2::codec::canonical_uuid;
use crate::v2::fetch::fetch;
use crate::v2::jsonrpc_internal::jsonrpc_internal;
use crate::v2::render::success;

use super::context_for::context_for;
use super::meta_for::meta_for;
use super::tool_names::MEMORY_GET_TOOL;
use super::v2_ceiling_source::V2CeilingSource;
use super::v2_core_memory_dependencies::V2CoreMemoryDependencies;
use super::v2_core_memory_operation::V2CoreMemoryOperation;
use super::v2_memory::V2Memory;
use super::v2_memory_depth::V2MemoryDepth;
use super::v2_memory_failure::V2MemoryFailure;
use super::v2_memory_get_request::V2MemoryGetRequest;

/// [`execute_memory_get`](fn@super::execute_memory_get) under the sensitivity ceiling `source` gives: the
/// live ledger's (`LiveGrant`) or one the caller fixes (`Fixed`). A row above
/// a `Some` ceiling is not found.
pub(crate) fn execute_memory_get_under(request: V2MemoryGetRequest, dependencies: &V2CoreMemoryDependencies<'_>, source: V2CeilingSource) -> Result<Value, JSONRPCError> {
    let meta = meta_for(&dependencies.meta, super::super::operation::V2OperationEffect::Read);
    let context = context_for(request.estate_id, dependencies, source);
    if let Err(failure) = dependencies.authorization.authorize(V2CoreMemoryOperation::Get, &context) {
        return Ok(failure.render(MEMORY_GET_TOOL, &meta));
    }
    match dependencies.service.get_memories(&context, &request) {
        Ok(memories) if memories.is_empty() => Ok(V2MemoryFailure::not_found().render(MEMORY_GET_TOOL, &meta)),
        Ok(mut memories) => {
            for memory in &mut memories {
                memory.fetch = fetch(memory.memory_id);
                project_depth(memory, request.depth, dependencies.reference_expansion_limits);
            }
            // A get on a row this session surfaced is a dereference: the estate
            // helped, and the reward sweep is how it learns that.
            dependencies.service.mark_dereferenced(
                &context,
                &memories.iter().map(|memory| memory.memory_id).collect::<Vec<_>>(),
                dependencies.surfaced_recall_ledger,
            );
            let compact = if request.depth == V2MemoryDepth::Skim {
                memories.iter().filter_map(|memory| memory.skim.as_ref().map(|skim|
                    format!("{}\n{}\ncomplete: {}; budgetHonored: {}\n{}", canonical_uuid(memory.memory_id), skim.text, skim.complete, skim.budget_honored, skim.savings)))
                    .collect::<Vec<_>>().join("\n\n")
            } else { format!("Fetched {} authorized memories.", memories.len()) };
            let mut response = success(MEMORY_GET_TOOL, &GetData { memories }, &meta, &compact).map_err(jsonrpc_internal)?;
            // Do not apply the generic compact-summary truncation to a preview
            // that is already budgeted and carries mandatory flags and savings.
            if request.depth == V2MemoryDepth::Skim {
                response["content"] = serde_json::json!([{"type":"text", "text":compact}]);
            }
            Ok(response)
        }
        Err(failure) => Ok(failure.render(MEMORY_GET_TOOL, &meta)),
    }
}

#[derive(Serialize)] struct GetData { memories: Vec<V2Memory> }

fn project_depth(memory: &mut V2Memory, depth: V2MemoryDepth, limits: ReferenceExpansionLimits) {
    memory.skim = None;
    match depth {
        V2MemoryDepth::Subject => {
            memory.distilled = None;
            memory.content = None;
            // depth:subject carries no tunnels key. Setting to None causes
            // skip_serializing_if = "Option::is_none" to omit the key entirely.
            memory.tunnels = None;
        }
        V2MemoryDepth::Distilled => {
            memory.distilled = memory.content.as_deref().map(|original| crate::recall_distillation::render(original, limits));
            memory.content = None;
            // depth:distilled carries no tunnels key — same rationale as Subject.
            memory.tunnels = None;
        }
        V2MemoryDepth::Skim => {
            memory.skim = memory.content.as_deref().map(|original| crate::recall_skim::render(original, limits));
            memory.distilled = None;
            memory.content = None;
            memory.tunnels = None;
            memory.placement = None;
            memory.filed_at = None;
            memory.event_time = None;
            memory.state = None;
            memory.trust = None;
            memory.sensitivity = None;
            memory.exportability = None;
            memory.confirmation = None;
            memory.lineage_id = None;
        }
        V2MemoryDepth::Full => {
            memory.distilled = memory.content.as_deref().map(|original| crate::recall_distillation::render(original, limits));
            // depth:full always emits the tunnels key. tunnels is already
            // Some(vec) from record(); no change needed here.
        }
    }
}
