//! `impl V2WriteJournalRequest`: decode.

use serving_lib::JsonValue;
use crate::v2::codec::{optional_uuid, required_string, strict_object, V2DecodeResult};

use super::decode_helpers::{nonempty, optional_date, optional_nonempty};
use super::V2WriteJournalRequest;

impl V2WriteJournalRequest { pub fn decode(v: &JsonValue) -> V2DecodeResult<Self> { let o=strict_object(v,["content","entry_time","tags","estate_id"])?; Ok(Self { content:nonempty(required_string(o,"content")?,"content")?, entry_time_millis:optional_date(o,"entry_time")?, tags:optional_nonempty(o,"tags")?, estate_id:optional_uuid(o,"estate_id")? }) } }
