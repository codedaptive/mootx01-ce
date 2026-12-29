use super::json_parse_error::JSONParseError;
use super::json_raw_nesting_scan::JSONRawNestingScan;
use super::json_utf8_gate::JSONUTF8Gate;
use super::json_value::JsonValue;

impl JsonValue {
    pub fn parse(bytes: &[u8]) -> Result<JsonValue, JSONParseError> {
        JSONUTF8Gate::require_utf8(bytes)?;
        JSONRawNestingScan::require_accepted_nesting(bytes)?;
        let parsed: serde_json::Value =
            serde_json::from_slice(bytes).map_err(|error| JSONParseError::Syntax(error.to_string()))?;
        Ok(JsonValue::try_from(parsed)?)
    }
}
