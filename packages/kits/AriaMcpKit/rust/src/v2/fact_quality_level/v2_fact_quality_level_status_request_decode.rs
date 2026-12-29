use serde_json::json;

use serving_lib::{JSONRPCError, JsonValue};

use super::{V2FactQualityLevelStatusRequest, FACT_QUALITY_LEVEL_STATUS_TOOL};

impl V2FactQualityLevelStatusRequest {
    pub fn decode(value: &JsonValue) -> Result<Self, JSONRPCError> {
        let object = value.as_object().ok_or_else(|| crate::v2::codec::not_an_object([]).into_jsonrpc_error())?;
        if let Some(key) = object.keys().next() {
            let message = format!("{FACT_QUALITY_LEVEL_STATUS_TOOL} is inspection-only in ARIA v2 and accepts no arguments");
            return Err(JSONRPCError {
                code: serving_lib::JSONRPCErrorCode::INVALID_PARAMS,
                message: message.clone(),
                data: Some(json!({
                    "code": "invalid_argument",
                    "path": crate::v2::codec::json_path_member(key, "$"),
                    "message": message,
                    "correction": format!("Call {FACT_QUALITY_LEVEL_STATUS_TOOL} with an empty arguments object."),
                })),
            });
        }
        Ok(Self)
    }
}
