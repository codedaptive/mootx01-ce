//! Decoding of `moot_withdraw_memory` arguments.

use serving_lib::JsonValue;
use crate::v2::codec::{optional_string, optional_uuid, required_uuid, strict_object, V2DecodeResult};

use super::V2WithdrawMemoryRequest;

impl V2WithdrawMemoryRequest {
    pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let object = strict_object(value, ["memory_id", "reason", "estate_id"])?;
        Ok(Self { memory_id: required_uuid(object, "memory_id")?, reason: optional_string(object, "reason")?.map(str::to_owned), estate_id: optional_uuid(object, "estate_id")? })
    }
}
