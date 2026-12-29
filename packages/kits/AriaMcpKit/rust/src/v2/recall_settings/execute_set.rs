//! The recall-setting set tools' execution.
use serde_json::{json, Value};

use genius_locus_kit::recall_settings::{RecallSettings, RecallSettingsError};

use serving_lib::JSONRPCError;
use crate::v2::{
    jsonrpc_internal::jsonrpc_internal,
    render::{refusal, success, V2OperationalRefusal, V2ResultMeta},
    write_confirmation::V2SettingSetConfirmation,
};

use super::lock_coordinator::lock_coordinator;
use super::reading::Reading;
use super::{V2RecallSetting, V2RecallSettingSetRequest};

/// Set the request's setting on the registry's coordinator and the estate's
/// preferences table, then read it back and reply with its write confirmation,
/// fed the call's `arguments` and the reading as the status tool's data. The
/// row's `updated_at` is the call's wall time.
pub fn execute_set(
    request: V2RecallSettingSetRequest,
    arguments: &Value,
    registry: &crate::estate_registry::EstateRegistry,
    meta: &V2ResultMeta,
) -> Result<Value, JSONRPCError> {
    let tool = request.setting.set_tool_name();
    let mut coord = lock_coordinator(registry)?;
    let value = &request.value;
    let now = crate::dispatch::wall_now();
    let written: Result<RecallSettings, RecallSettingsError> = match request.setting {
        V2RecallSetting::Effort => RecallSettings::effort_named(value).and_then(|e| coord.set_recall_effort(e, now)),
        V2RecallSetting::CandidatePick =>
            RecallSettings::candidate_pick_named(value).and_then(|p| coord.set_candidate_pick(p, now)),
    };
    let settings = match written {
        Ok(settings) => settings,
        Err(RecallSettingsError::NotPersisted) => return Ok(refusal(tool, &V2OperationalRefusal {
            code: "recall_settings_unavailable".to_owned(),
            message: "This server has no estate preferences table, so the recall setting cannot be persisted.".to_owned(),
            retryable: false,
            recovery: None,
        }, meta)),
        Err(error) => return Ok(refusal(tool, &V2OperationalRefusal {
            code: "recall_settings_unwritten".to_owned(),
            message: format!("The recall setting was not saved: {error}."),
            retryable: false,
            recovery: Some(json!({"tool": request.setting.status_tool_name(), "arguments": {}})),
        }, meta)),
    };
    let reading = Reading::of(request.setting, &settings, &coord).data(request.setting);
    let reply = match request.setting {
        V2RecallSetting::Effort => V2SettingSetConfirmation::effort(arguments, &reading),
        V2RecallSetting::CandidatePick => V2SettingSetConfirmation::candidate_pick(arguments, &reading),
    };
    success(tool, &reply.data, meta, &reply.text).map_err(jsonrpc_internal)
}
