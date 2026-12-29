//! `impl V2ConnectionMapRequest`: decode.

use serving_lib::JsonValue;
use crate::v2::codec::{optional_uuid, required_uuid, strict_object, V2DecodeResult};

use super::decode_helpers::bounded;
use super::V2ConnectionMapRequest;

impl V2ConnectionMapRequest { pub fn decode(v: &JsonValue) -> V2DecodeResult<Self> { let o = strict_object(v,["memory_id","depth","limit","estate_id"])?; Ok(Self { memory_id: required_uuid(o,"memory_id")?, depth: bounded(o,"depth",1,50)?, limit: bounded(o,"limit",50,500)?, estate_id: optional_uuid(o,"estate_id")? }) } }
