use serde_json::{json, Value};

use serving_lib::JSONRPCError;
use crate::v2::jsonrpc_internal::jsonrpc_internal;
use crate::v2::render::{refusal, success, V2OperationalRefusal, V2ResultMeta};
use crate::v2::write_confirmation::V2SettingSetConfirmation;

use super::level_json::level_json;
use super::table::table;
use super::{levels, V2FactQualityLevelSetRequest, FACT_QUALITY_LEVEL_SET_TOOL, FACT_QUALITY_LEVEL_STATUS_TOOL};

/// Set the request's kind in the served estate, then read it back and reply
/// with its write confirmation, fed the call's `arguments` and the kind read
/// back as `{kind, level, origin}`. The row's `updated_at` is the call's wall
/// time.
pub fn execute_set(
    request: V2FactQualityLevelSetRequest,
    arguments: &Value,
    registry: &crate::estate_registry::EstateRegistry,
    meta: &V2ResultMeta,
) -> Result<Value, JSONRPCError> {
    // A storage failure is worded without the storage's detail.
    let unwritten = || refusal(FACT_QUALITY_LEVEL_SET_TOOL, &V2OperationalRefusal {
        code: "fact_quality_level_unwritten".to_owned(),
        message: "The fact quality level was not saved: the estate preferences could not be written.".to_owned(),
        retryable: false,
        recovery: Some(json!({"tool": FACT_QUALITY_LEVEL_STATUS_TOOL, "arguments": {}})),
    }, meta);
    let Some(table) = table(registry)? else { return Ok(unwritten()) };
    if table.set_quality_level(&request.kind, &request.level, crate::dispatch::wall_now()).is_err() {
        return Ok(unwritten());
    }
    let Ok(rows) = table.quality_level_rows() else { return Ok(unwritten()) };
    // One kind asked, so `levels` returns exactly one row.
    let read_back = level_json(&levels(&rows, &[request.kind.as_str()])[0]);
    let reply = V2SettingSetConfirmation::fact_quality_level(arguments, &read_back);
    success(FACT_QUALITY_LEVEL_SET_TOOL, &reply.data, meta, &reply.text).map_err(jsonrpc_internal)
}
