//! Decoding of `moot_confirm_memory` arguments.

use serving_lib::JsonValue;
use crate::v2::codec::{optional_uuid, required_uuid, strict_object, V2DecodeResult};

use super::V2ConfirmMemoryRequest;

impl V2ConfirmMemoryRequest {
    pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let object = strict_object(value, ["memory_id", "estate_id"])?;
        Ok(Self { memory_id: required_uuid(object, "memory_id")?, estate_id: optional_uuid(object, "estate_id")? })
    }
}
