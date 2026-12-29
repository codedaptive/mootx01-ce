use serde_json::Value;

use serving_lib::JSONRPCError;

use super::execute_memory_get_under::execute_memory_get_under;
use super::v2_ceiling_source::V2CeilingSource;
use super::v2_core_memory_dependencies::V2CoreMemoryDependencies;
use super::v2_memory_get_request::V2MemoryGetRequest;

pub fn execute_memory_get(request: V2MemoryGetRequest, dependencies: &V2CoreMemoryDependencies<'_>) -> Result<Value, JSONRPCError> {
    execute_memory_get_under(request, dependencies, V2CeilingSource::LiveGrant)
}
