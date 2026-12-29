//! The strict argument decoder of `V2SynthesizeRequest`.
use serving_lib::JsonValue;
use crate::v2::codec::{optional_integer, optional_string, optional_uuid, strict_object, V2DecodeResult};

use super::positive_limit::positive_limit;
use super::V2SynthesizeRequest;

impl V2SynthesizeRequest {
    pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let object = strict_object(value, ["query", "filter", "wing", "limit", "estate_id"])?;
        Ok(Self {
            query: optional_string(object, "query")?.map(str::to_owned),
            filter: optional_string(object, "filter")?.map(str::to_owned),
            wing: optional_string(object, "wing")?.map(str::to_owned),
            limit: positive_limit(optional_integer(object, "limit")?, "limit")?,
            estate_id: optional_uuid(object, "estate_id")?,
        })
    }
}
