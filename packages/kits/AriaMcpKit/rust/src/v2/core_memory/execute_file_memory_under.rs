//! `execute_file_memory_under`: `moot_file_memory` with the context a
//! [`V2CeilingSource`] gives.

use serde_json::Value;

use serving_lib::JSONRPCError;
use crate::v2::jsonrpc_internal::jsonrpc_internal;
use crate::v2::render::success;
use crate::v2::write_confirmation::V2FileMemoryConfirmation;

use super::context_for::context_for;
use super::filed_memory_outcome;
use super::meta_for::meta_for;
use super::tool_names::FILE_MEMORY_TOOL;
use super::v2_ceiling_source::V2CeilingSource;
use super::v2_core_memory_dependencies::V2CoreMemoryDependencies;
use super::v2_core_memory_operation::V2CoreMemoryOperation;
use super::v2_file_memory_request::V2FileMemoryRequest;

/// [`execute_file_memory`](fn@super::execute_file_memory) with the context `source` gives: the live
/// ledger's grant (`LiveGrant`) or one the caller fixes (`Fixed`), which
/// authorization sees. The request files as sent: a grant lifts reads and
/// never raises a filing's tier, so an omitted sensitivity files at the
/// storage default and an explicit tier files as given. The success
/// reply is `V2FileMemoryConfirmation::file` over the call's `arguments` and
/// the stored drawer, on every lane that files a memory.
pub(crate) fn execute_file_memory_under(request: V2FileMemoryRequest, arguments: &Value, dependencies: &V2CoreMemoryDependencies<'_>, source: V2CeilingSource) -> Result<Value, JSONRPCError> {
    let meta = meta_for(&dependencies.meta, super::super::operation::V2OperationEffect::Write);
    let context = context_for(request.estate_id, dependencies, source);
    if let Err(failure) = dependencies.authorization.authorize(V2CoreMemoryOperation::File, &context) {
        return Ok(failure.render(FILE_MEMORY_TOOL, &meta));
    }
    match dependencies.service.file_memory(&context, &request) {
        Ok(filed) => {
            let reply = V2FileMemoryConfirmation::file(arguments, &filed_memory_outcome::filed_memory_outcome(&filed));
            success(FILE_MEMORY_TOOL, &reply.data, &meta, &reply.text).map_err(jsonrpc_internal)
        }
        Err(failure) => Ok(failure.render(FILE_MEMORY_TOOL, &meta)),
    }
}
