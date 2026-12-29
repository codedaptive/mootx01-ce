//! `impl V2RetireFactRequest`: decode.

use serving_lib::JsonValue;
use crate::v2::codec::{optional_uuid, required_uuid, strict_object, V2DecodeResult};

use super::decode_helpers::optional_nonempty;
use super::V2RetireFactRequest;

impl V2RetireFactRequest {
    pub fn decode(v: &JsonValue) -> V2DecodeResult<Self> {
        let o=strict_object(v,["fact_id","reason","estate_id"])?;
        Ok(Self {
            fact_id: required_uuid(o,"fact_id")?,
            // optional_nonempty checks for empty string only; no length cap applies to reason.
            reason: optional_nonempty(o,"reason")?,
            estate_id: optional_uuid(o,"estate_id")?,
        })
    }
}
