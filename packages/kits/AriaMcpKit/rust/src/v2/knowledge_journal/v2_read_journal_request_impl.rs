//! `impl V2ReadJournalRequest`: decode.

use serving_lib::JsonValue;
use crate::v2::codec::{optional_uuid, strict_object, V2DecodeResult, V2InvalidArgument};

use super::decode_helpers::{bounded, optional_date};
use super::V2ReadJournalRequest;

impl V2ReadJournalRequest { pub fn decode(v: &JsonValue) -> V2DecodeResult<Self> { let o=strict_object(v,["limit","before","after","estate_id"])?; let limit=bounded(o,"limit",10,500)?; let before=optional_date(o,"before")?; let after=optional_date(o,"after")?; if matches!((after,before),(Some(a),Some(b)) if a>=b) { return Err(V2InvalidArgument::new("$.after","Argument 'after' must be earlier than 'before'.")); } Ok(Self { limit, before_millis:before, after_millis:after, estate_id:optional_uuid(o,"estate_id")? }) } }
