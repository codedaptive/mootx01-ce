use serving_lib::JsonValue;
use crate::v2::codec::{optional_integer, optional_uuid, strict_object, V2DecodeResult, V2InvalidArgument};

use super::cache_limits::MAX_CANDIDATES_PER_ANALYSIS;
use super::v2_contradiction_hunt_request::V2ContradictionHuntRequest;

impl V2ContradictionHuntRequest {
    /// Decode order: the estate first, then the limit (default 50) inside
    /// 1...1000.
    pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let object = strict_object(value, ["limit", "estate_id"])?;
        let estate_id = optional_uuid(object, "estate_id")?;
        let limit = optional_integer(object, "limit")?;
        if limit.is_some_and(|value| value < 1 || value as usize > MAX_CANDIDATES_PER_ANALYSIS) {
            return Err(V2InvalidArgument::new(
                "$.limit",
                format!("limit must be between 1 and {MAX_CANDIDATES_PER_ANALYSIS}."),
            ));
        }
        Ok(Self {
            estate_id,
            limit: limit.map(|value| value as usize),
        })
    }
}
