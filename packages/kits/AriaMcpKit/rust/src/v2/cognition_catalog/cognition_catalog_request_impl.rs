use serving_lib::JsonValue;
use crate::v2::codec::{optional_uuid, strict_object, V2DecodeResult};

use super::CognitionCatalogRequest;

impl CognitionCatalogRequest {
    pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let object = strict_object(value, ["verbose", "estate_id"])?;
        let verbose = crate::v2::codec::optional_bool(object, "verbose")?.unwrap_or(false);
        Ok(Self {
            verbose,
            estate_id: optional_uuid(object, "estate_id")?,
        })
    }
}
