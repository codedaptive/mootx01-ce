//! `impl V2ConnectionProposalsRequest`: decode.

use serving_lib::JsonValue;
use crate::v2::codec::{optional_uuid, strict_object, V2DecodeResult};

use super::decode_helpers::bounded;
use super::V2ConnectionProposalsRequest;

impl V2ConnectionProposalsRequest { pub fn decode(v: &JsonValue) -> V2DecodeResult<Self> { let o = strict_object(v,["limit","estate_id"])?; Ok(Self { limit: bounded(o,"limit",50,500)?, estate_id: optional_uuid(o,"estate_id")? }) } }
