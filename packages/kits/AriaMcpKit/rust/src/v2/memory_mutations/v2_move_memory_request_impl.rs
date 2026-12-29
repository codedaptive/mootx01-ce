//! Decoding of `moot_move_memory` arguments.

use serving_lib::JsonValue;
use crate::v2::codec::{optional_uuid, required_uuid, strict_object, V2DecodeResult};

use super::required_nonempty::required_nonempty;
use super::V2MoveMemoryRequest;

impl V2MoveMemoryRequest {
    pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let object = strict_object(value, ["memory_id", "wing", "room", "estate_id"])?;
        let memory_id = required_uuid(object, "memory_id")?;
        let wing = required_nonempty(object, "wing")?;
        let room = required_nonempty(object, "room")?;
        Ok(Self { memory_id, wing, room, estate_id: optional_uuid(object, "estate_id")? })
    }
}
