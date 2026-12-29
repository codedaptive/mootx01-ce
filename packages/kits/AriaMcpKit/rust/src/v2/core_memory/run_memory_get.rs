use serde_json::Value;

use serving_lib::{JSONRPCError, JsonValue};
use crate::v2::codec::V2InvalidArgument;

use super::execute_memory_get::execute_memory_get;
use super::v2_core_memory_dependencies::V2CoreMemoryDependencies;
use super::v2_memory_get_request::V2MemoryGetRequest;

pub fn run_memory_get(arguments: &JsonValue, dependencies: &V2CoreMemoryDependencies<'_>) -> Result<Value, JSONRPCError> {
    let request = V2MemoryGetRequest::decode(arguments).map_err(V2InvalidArgument::into_jsonrpc_error)?;
    execute_memory_get(request, dependencies)
}
