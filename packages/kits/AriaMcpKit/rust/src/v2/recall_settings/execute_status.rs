//! The recall-setting status tools' execution.
use serde_json::Value;

use serving_lib::JSONRPCError;
use crate::v2::{
    jsonrpc_internal::jsonrpc_internal,
    render::{success, V2ResultMeta},
};

use super::lock_coordinator::lock_coordinator;
use super::reading::Reading;
use super::{V2RecallSetting, V2RecallSettingStatusRequest};

/// Report the request's setting on the registry's coordinator. Reads only: the
/// coordinator's settings and the estate's preferences table.
pub fn execute_status(
    request: V2RecallSettingStatusRequest,
    registry: &crate::estate_registry::EstateRegistry,
    meta: &V2ResultMeta,
) -> Result<Value, JSONRPCError> {
    let coord = lock_coordinator(registry)?;
    let setting = request.setting;
    let reading = Reading::of(setting, &coord.recall_settings(), &coord);
    let label = match setting {
        V2RecallSetting::Effort => "Recall effort",
        V2RecallSetting::CandidatePick => "Candidate pick",
    };
    let mut text = format!("{label} is {} ({}).", reading.value, reading.origin);
    if let Some(held) = reading.persisted {
        text.push_str(&if held == "refused" {
            " The estate preferences are refused; this server keeps the value above.".to_string()
        } else {
            format!(" The estate preferences hold {held}, which this server takes at its next start.")
        });
    }
    success(setting.status_tool_name(), &reading.data(setting), meta, &text).map_err(jsonrpc_internal)
}
