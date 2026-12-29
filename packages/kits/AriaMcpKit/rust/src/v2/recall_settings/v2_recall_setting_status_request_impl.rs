//! Decoding of a recall-setting status call: no argument is accepted.
use serde_json::json;

use serving_lib::{JSONRPCError, JsonValue};

use super::{V2RecallSetting, V2RecallSettingStatusRequest};

impl V2RecallSettingStatusRequest {
    pub fn decode(setting: V2RecallSetting, value: &JsonValue) -> Result<Self, JSONRPCError> {
        let object = value
            .as_object()
            .ok_or_else(|| crate::v2::codec::not_an_object([]).into_jsonrpc_error())?;
        if let Some(key) = object.keys().next() {
            let tool = setting.status_tool_name();
            let message = format!("{tool} is inspection-only in ARIA v2 and accepts no arguments");
            // The status-specific sentence (moot_monitoring_status's form), not
            // the codec's unknown-argument error.
            return Err(JSONRPCError {
                code: serving_lib::JSONRPCErrorCode::INVALID_PARAMS,
                message: message.clone(),
                data: Some(json!({
                    "code": "invalid_argument",
                    "path": crate::v2::codec::json_path_member(key, "$"),
                    "message": message,
                    "correction": format!("Call {tool} with an empty arguments object."),
                })),
            });
        }
        Ok(Self { setting })
    }
}
