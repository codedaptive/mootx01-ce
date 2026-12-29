//! `impl V2ConnectionSearchRequest`: decode.

use serving_lib::JsonValue;
use crate::v2::codec::{optional_string, optional_uuid, required_uuid, strict_object, V2DecodeResult, V2InvalidArgument};

use super::decode_helpers::{bounded, optional_nonempty};
use super::{V2ConnectionDirection, V2ConnectionSearchRequest};

impl V2ConnectionSearchRequest { pub fn decode(v: &JsonValue) -> V2DecodeResult<Self> { let o = strict_object(v, ["memory_id", "relationship", "direction", "limit", "estate_id"])?; Ok(Self { memory_id: required_uuid(o,"memory_id")?, relationship: optional_nonempty(o,"relationship")?, direction: match optional_string(o,"direction")? { None|Some("both")=>V2ConnectionDirection::Both, Some("outgoing")=>V2ConnectionDirection::Outgoing, Some("incoming")=>V2ConnectionDirection::Incoming, _=>return Err(V2InvalidArgument::new("$.direction","Argument 'direction' must be outgoing, incoming, or both.")) }, limit: bounded(o,"limit",50,500)?, estate_id: optional_uuid(o,"estate_id")? }) } }
