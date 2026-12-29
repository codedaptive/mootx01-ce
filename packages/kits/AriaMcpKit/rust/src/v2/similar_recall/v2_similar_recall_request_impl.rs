//! The strict argument decoder of `V2SimilarRecallRequest`.
use serving_lib::JsonValue;
use crate::v2::codec::{optional_integer, optional_uuid, required_string, strict_object, V2DecodeResult, V2InvalidArgument};

use super::{V2SimilarRecallRequest, SIMILAR_RECALL_DEFAULT_LIMIT, SIMILAR_RECALL_MAX_LIMIT, SIMILAR_RECALL_MIN_LIMIT};

impl V2SimilarRecallRequest {
    /// Strict decode: `query` required and non-blank, `limit` within
    /// `1..=50` (default 10), `estate_id` an optional UUID, nothing else.
    pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let object = strict_object(value, ["query", "limit", "estate_id"])?;
        let query = required_string(object, "query")?;
        if query.trim().is_empty() {
            return Err(V2InvalidArgument::new("$.query", "Argument 'query' must not be empty."));
        }
        let limit = optional_integer(object, "limit")?.unwrap_or(SIMILAR_RECALL_DEFAULT_LIMIT);
        if !(SIMILAR_RECALL_MIN_LIMIT..=SIMILAR_RECALL_MAX_LIMIT).contains(&limit) {
            return Err(V2InvalidArgument::new(
                "$.limit",
                format!("Argument 'limit' must be between {SIMILAR_RECALL_MIN_LIMIT} and {SIMILAR_RECALL_MAX_LIMIT}."),
            ));
        }
        Ok(Self {
            query: query.to_owned(),
            limit: limit as usize,
            estate_id: optional_uuid(object, "estate_id")?,
        })
    }
}
