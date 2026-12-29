use serde_json::{json, Value};

use genius_locus_kit::estate_preference_table::JevJudgeSettingError;

use serving_lib::JSONRPCError;
use crate::v2::jsonrpc_internal::jsonrpc_internal;
use crate::v2::render::{refusal, success, V2OperationalRefusal, V2ResultMeta};
use crate::v2::write_confirmation::V2SettingSetConfirmation;

use super::state_json::state_json;
use super::table::table;
use super::{V2JevJudgeSetRequest, JEV_JUDGE_SET_TOOL, JEV_JUDGE_STATUS_TOOL};

/// Change the Jev judge setting of the served estate, then read it back and
/// reply with its write confirmation, fed the call's `arguments` and the state
/// read back as `{judge, origin, key_set}`. The rows' `updated_at` is the
/// call's wall time.
pub fn execute_set(
    request: V2JevJudgeSetRequest,
    arguments: &Value,
    registry: &crate::estate_registry::EstateRegistry,
    meta: &V2ResultMeta,
) -> Result<Value, JSONRPCError> {
    let unwritten = |message: String| refusal(JEV_JUDGE_SET_TOOL, &V2OperationalRefusal {
        code: "jev_judge_unwritten".to_owned(),
        message,
        retryable: false,
        recovery: Some(json!({"tool": JEV_JUDGE_STATUS_TOOL, "arguments": {}})),
    }, meta);
    // A storage failure is worded without the storage's detail.
    let storage_message = "The Jev judge setting was not saved: the estate preferences could not be written.".to_owned();
    let Some(table) = table(registry)? else { return Ok(unwritten(storage_message)) };
    match table.set_jev_judge(request.judge.as_deref(), None, request.clear_key, false,
                              crate::dispatch::wall_now()) {
        Ok(state) => {
            let reply = V2SettingSetConfirmation::jev_judge(arguments, &state_json(&state));
            success(JEV_JUDGE_SET_TOOL, &reply.data, meta, &reply.text).map_err(jsonrpc_internal)
        }
        Err(JevJudgeSettingError::Storage(_)) => Ok(unwritten(storage_message)),
        Err(error) => Ok(unwritten(format!("The Jev judge setting was not saved: {error}."))),
    }
}
