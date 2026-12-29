//! The argument decoder of one `V2MigrationEntry`.
use serving_lib::JsonValue;
use crate::v2::codec::{required_string, strict_object, V2DecodeResult, V2InvalidArgument};

use super::V2MigrationEntry;

impl V2MigrationEntry {
    /// Decode one entry; every error path is relative to the entry (`$`,
    /// `$.id`, `$.tags[0]`), and the caller re-roots it under `$.entries[i]`.
    pub(super) fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let object = strict_object(value, ["id", "content", "tags"])?;
        // Validation order: id, content, then the tags.
        let id = required_string(object, "id")?.to_owned();
        let content = required_string(object, "content")?.to_owned();
        let tags = match object.get("tags") {
            None => Vec::new(),
            Some(JsonValue::Array(values)) => values
                .iter()
                .enumerate()
                .map(|(index, value)| match value {
                    JsonValue::String(value) => Ok(value.clone()),
                    _ => Err(V2InvalidArgument::new(
                        format!("$.tags[{index}]"),
                        "Each tag must be a string.",
                    )),
                })
                .collect::<V2DecodeResult<Vec<_>>>()?,
            Some(_) => return Err(V2InvalidArgument::new("$.tags", "Argument 'tags' must be an array of strings.")),
        };
        Ok(Self { id, content, tags })
    }
}
