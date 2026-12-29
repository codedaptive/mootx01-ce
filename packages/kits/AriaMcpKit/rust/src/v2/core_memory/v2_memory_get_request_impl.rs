use std::collections::BTreeSet;

use serving_lib::JsonValue;
use crate::v2::codec::{optional_string, optional_uuid, strict_object, V2DecodeResult, V2InvalidArgument};

use super::request_limits::MAX_GET_IDS;
use super::v2_memory_depth::V2MemoryDepth;
use super::v2_memory_get_request::V2MemoryGetRequest;

impl V2MemoryGetRequest {
    pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let object = strict_object(value, ["memory_id", "memory_ids", "depth", "estate_id"])?;
        // Exactly one of the two keys, then
        // the batch's shape, size, elements and uniqueness, in that order.
        let memory_ids = match crate::v2::codec::require_exactly_one(object, &["memory_id", "memory_ids"])? {
            "memory_id" => vec![crate::v2::codec::required_uuid(object, "memory_id")?],
            _ => {
                let values = object.get("memory_ids").and_then(JsonValue::as_array)
                    .filter(|values| !values.is_empty())
                    .ok_or_else(|| V2InvalidArgument::new("$.memory_ids", "Argument 'memory_ids' must be a non-empty UUID array."))?;
                if values.len() > MAX_GET_IDS {
                    return Err(V2InvalidArgument::new("$.memory_ids", format!("Argument 'memory_ids' may contain at most {MAX_GET_IDS} UUIDs.")));
                }
                let ids = values.iter().enumerate().map(|(index, value)| {
                    value.as_str().and_then(|raw| crate::v2::codec::decode_uuid(raw, "$").ok()).ok_or_else(|| V2InvalidArgument::new(
                        format!("$.memory_ids[{index}]"), format!("Argument 'memory_ids[{index}]' must be a UUID.")))
                }).collect::<V2DecodeResult<Vec<_>>>()?;
                if ids.iter().collect::<BTreeSet<_>>().len() != ids.len() {
                    return Err(V2InvalidArgument::new("$.memory_ids", "Argument 'memory_ids' must not contain duplicates."));
                }
                ids
            }
        };
        // Decode order: depth, then the estate.
        let depth = V2MemoryDepth::decode(optional_string(object, "depth")?)?;
        Ok(Self { estate_id: optional_uuid(object, "estate_id")?, memory_ids, depth })
    }
}
