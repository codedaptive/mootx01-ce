use serde_json::Value;

use serving_lib::JSONRPCError;

use super::execute_memory_search_under::execute_memory_search_under;
use super::v2_ceiling_source::V2CeilingSource;
use super::v2_core_memory_dependencies::V2CoreMemoryDependencies;
use super::v2_memory_search_request::V2MemorySearchRequest;

pub fn execute_memory_search(request: V2MemorySearchRequest, dependencies: &V2CoreMemoryDependencies<'_>) -> Result<Value, JSONRPCError> {
    execute_memory_search_under(request, dependencies, V2CeilingSource::LiveGrant)
}
