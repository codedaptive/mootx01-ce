//! Decoding of transcript recall arguments.

use serving_lib::JsonValue;
use crate::v2::codec::{optional_uuid, required_string, strict_object, V2DecodeResult, V2InvalidArgument};

use super::V2TranscriptRecallRequest;

impl V2TranscriptRecallRequest {
    pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let object = strict_object(value, ["query", "estate_id"])?;
        let query = required_string(object, "query")?;
        if query.trim().is_empty() {
            return Err(V2InvalidArgument::new("$.query", "Argument 'query' must not be empty."));
        }
        Ok(Self { query: query.to_owned(), estate_id: optional_uuid(object, "estate_id")? })
    }
}
