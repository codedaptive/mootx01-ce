use serde_json::Value;

use serving_lib::JSONRPCError;

use super::execute_file_memory_under::execute_file_memory_under;
use super::v2_ceiling_source::V2CeilingSource;
use super::v2_core_memory_dependencies::V2CoreMemoryDependencies;
use super::v2_file_memory_request::V2FileMemoryRequest;

/// File one memory under the live grant ledger. `arguments` is the call's
/// argument object, which the reply's confirmation reads to tell an omitted
/// wing, tier or event time from a sent one.
pub fn execute_file_memory(request: V2FileMemoryRequest, arguments: &Value, dependencies: &V2CoreMemoryDependencies<'_>) -> Result<Value, JSONRPCError> {
    execute_file_memory_under(request, arguments, dependencies, V2CeilingSource::LiveGrant)
}
