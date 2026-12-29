//! `decode`: run a public v2 decoder over an operation's arguments.

use serde_json::{Map, Value};

use serving_lib::JsonValue;
use crate::v2::codec::V2DecodeResult;

/// Decode `arguments` with a public v2 decoder; its refusal's message is the
/// operation's failure.
pub(super) fn decode<T>(arguments: &Map<String, Value>, decoder: impl FnOnce(&JsonValue) -> V2DecodeResult<T>) -> Result<T, String> {
    decoder(&JsonValue::try_from(Value::Object(arguments.clone())).map_err(|error| error.to_string())?).map_err(|error| error.message)
}
