//! `impl V2FileFactRequest`: decode.

use serving_lib::JsonValue;
use crate::v2::codec::{optional_uuid, required_string, strict_object, V2DecodeResult};

use super::decode_helpers::{fact_subject, nonempty, optional_date};
use super::V2FileFactRequest;

impl V2FileFactRequest { pub fn decode(v: &JsonValue) -> V2DecodeResult<Self> { let o = strict_object(v,["subject","predicate","object","source_memory_id","event_time","estate_id"])?; let subject=fact_subject(required_string(o,"subject")?)?; Ok(Self { subject, predicate: nonempty(required_string(o,"predicate")?,"predicate")?, object: nonempty(required_string(o,"object")?,"object")?, source_memory_id: optional_uuid(o,"source_memory_id")?, event_time_millis: optional_date(o,"event_time")?, estate_id: optional_uuid(o,"estate_id")? }) } }
