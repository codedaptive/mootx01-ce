//! `impl V2VaultJobRequest`: decode.

use serving_lib::JsonValue;
use crate::v2::codec::{required_uuid, strict_object, V2DecodeResult};

use super::V2VaultJobRequest;

impl V2VaultJobRequest { pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> { let o = strict_object(value, ["job_id"])?; Ok(Self { job_id: required_uuid(o, "job_id")? }) } }
