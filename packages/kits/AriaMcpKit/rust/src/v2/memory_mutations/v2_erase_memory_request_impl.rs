//! Decoding of `moot_erase_memory` arguments.

use serving_lib::JsonValue;
use crate::v2::codec::{
    optional_string, optional_uuid, required_bool, required_uuid, strict_object, V2DecodeResult, V2InvalidArgument,
};

use super::V2EraseMemoryRequest;

impl V2EraseMemoryRequest {
    pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let object = strict_object(value, ["memory_id", "confirmation", "reason", "estate_id"])?;
        // Decode order: the identity, then the confirmation, which must be true.
        let memory_id = required_uuid(object, "memory_id")?;
        let confirmation = required_bool(object, "confirmation")?;
        if !confirmation {
            return Err(V2InvalidArgument::new("$.confirmation", "Argument 'confirmation' must be true.")
                .correction("Set confirmation to the boolean true to erase a memory."));
        }
        Ok(Self {
            memory_id,
            confirmation,
            reason: optional_string(object, "reason")?.map(str::to_owned),
            estate_id: optional_uuid(object, "estate_id")?,
        })
    }
}
