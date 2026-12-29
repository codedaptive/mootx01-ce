use serde_json::Value;

use genius_locus_kit::estate_preference_table::JevJudgeSettingState;

use serving_lib::JSONRPCError;
use crate::v2::jsonrpc_internal::jsonrpc_internal;
use crate::v2::render::{refusal, success, V2OperationalRefusal, V2ResultMeta};

use super::state_json::state_json;
use super::table::table;
use super::{V2JevJudgeStatusRequest, CHANGE_TAKES_EFFECT, JEV_JUDGE_STATUS_TOOL};

/// Report the Jev judge setting of the served estate. Reads only.
pub fn execute_status(
    _request: V2JevJudgeStatusRequest,
    registry: &crate::estate_registry::EstateRegistry,
    meta: &V2ResultMeta,
) -> Result<Value, JSONRPCError> {
    match table(registry)?.map(|table| table.jev_judge_state()) {
        Some(Ok(state)) => render(&state, meta),
        _ => Ok(refusal(JEV_JUDGE_STATUS_TOOL, &V2OperationalRefusal {
            code: "jev_judge_unavailable".to_owned(),
            message: "The estate preferences could not be read.".to_owned(),
            retryable: true,
            recovery: None,
        }, meta)),
    }
}

/// The status envelope for `state`: data `{judge, origin, key_set}`.
fn render(state: &JevJudgeSettingState, meta: &V2ResultMeta) -> Result<Value, JSONRPCError> {
    let text = format!(
        "Jev judge is {} ({}); {}. {CHANGE_TAKES_EFFECT}",
        state.judge, state.origin, if state.key_set { "a key is set" } else { "no key is set" });
    success(JEV_JUDGE_STATUS_TOOL, &state_json(state), meta, &text).map_err(jsonrpc_internal)
}
