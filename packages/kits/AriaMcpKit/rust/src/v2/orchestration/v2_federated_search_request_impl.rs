//! The strict argument decoder of `V2FederatedSearchRequest`.
use serving_lib::JsonValue;
use crate::v2::codec::{optional_integer, optional_string, optional_uuid, strict_object, V2DecodeResult};

use super::positive_limit::positive_limit;
use super::V2FederatedSearchRequest;

impl V2FederatedSearchRequest {
    pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let object = strict_object(value, [
            "requester_estate_id", "filter", "limit", "ordering", "hydration_level",
        ])?;
        // Validation order: requester, filter, ordering, hydration level, limit.
        let requester_estate_id = optional_uuid(object, "requester_estate_id")?;
        let filter = optional_string(object, "filter")?.map(str::to_owned);
        let ordering = optional_string(object, "ordering")?.map(str::to_owned);
        let hydration_level = optional_string(object, "hydration_level")?.map(str::to_owned);
        let limit = positive_limit(optional_integer(object, "limit")?, "limit")?;
        Ok(Self { requester_estate_id, filter, limit, ordering, hydration_level })
    }
}
