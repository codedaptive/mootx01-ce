use serde_json::Value;

use serving_lib::{to_sj, JSONRPCError, JsonValue};
use crate::v2::codec::V2InvalidArgument;

use super::execute_file_memory::execute_file_memory;
use super::v2_core_memory_dependencies::V2CoreMemoryDependencies;
use super::v2_file_memory_request::V2FileMemoryRequest;

/// Decodes the arguments and files the memory (`execute_file_memory`).
/// It makes no estate check, so the caller admits the request's `estate_id`
/// first, as the live surface does with `core_memory_estate_refusal` in
/// `surface/core_memory_estate_refusal.rs`.
pub fn run_file_memory(arguments: &JsonValue, dependencies: &V2CoreMemoryDependencies<'_>) -> Result<Value, JSONRPCError> {
    let request = V2FileMemoryRequest::decode(arguments).map_err(V2InvalidArgument::into_jsonrpc_error)?;
    execute_file_memory(request, &to_sj(arguments.clone()), dependencies)
}
