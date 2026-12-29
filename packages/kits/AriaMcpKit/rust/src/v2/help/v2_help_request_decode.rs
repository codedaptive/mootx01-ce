use serving_lib::JsonValue;
use crate::v2::codec::{optional_string, reject_unknown_fields, strict_object, V2DecodeResult};
use super::v2_help_request::V2HelpRequest;

impl V2HelpRequest {
    pub fn decode(arguments: &JsonValue) -> V2DecodeResult<Self> {
        let object = strict_object(arguments, ["intent", "tool"])?;
        reject_unknown_fields(object, ["intent", "tool"])?;
        // Both keys present is a conflict, checked before either value is read.
        if object.contains_key("intent") && object.contains_key("tool") {
            crate::v2::codec::require_exactly_one(object, &["intent", "tool"])?;
        }
        let intent = optional_string(object, "intent")?.map(str::to_owned);
        let tool = optional_string(object, "tool")?.map(str::to_owned);
        Ok(Self { intent, tool })
    }
}
