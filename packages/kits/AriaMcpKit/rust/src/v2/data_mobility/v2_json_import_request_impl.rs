//! `impl V2JsonImportRequest`: decode.

use serving_lib::JsonValue;
use crate::v2::codec::{optional_bool, optional_uuid, strict_object, V2DecodeResult};

use super::decode_helpers::{text, topics_mode};
use super::V2JsonImportRequest;

impl V2JsonImportRequest {
    pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        // return_id_map is accepted alongside path and estate_id, as the catalog
        // advertises.
        let o = strict_object(value, ["path", "estate_id", "return_id_map", "topics"])?;
        let return_id_map = optional_bool(o, "return_id_map")?.unwrap_or(false);
        Ok(Self {
            path: text(o, "path")?,
            estate_id: optional_uuid(o, "estate_id")?,
            return_id_map, topics: topics_mode(o)?,
        })
    }
}
