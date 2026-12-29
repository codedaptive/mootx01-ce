//! `impl V2DatasetStatsRequest`: decode.

use serving_lib::JsonValue;
use crate::v2::codec::{optional_string, optional_uuid, required_uuid, strict_object, V2DecodeResult};

use super::V2DatasetStatsRequest;

impl V2DatasetStatsRequest { pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> { let o = strict_object(value, ["dataset_id", "column", "estate_id"])?; Ok(Self { dataset_id: required_uuid(o, "dataset_id")?, column: optional_string(o, "column")?.map(str::to_owned), estate_id: optional_uuid(o, "estate_id")? }) } }
