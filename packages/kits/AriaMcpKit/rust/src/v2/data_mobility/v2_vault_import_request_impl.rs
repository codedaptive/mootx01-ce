//! `impl V2VaultImportRequest`: decode.

use serving_lib::JsonValue;
use crate::v2::codec::{optional_string, optional_uuid, strict_object, V2DecodeResult};

use super::decode_helpers::text;
use super::V2VaultImportRequest;

impl V2VaultImportRequest { pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> { let o = strict_object(value, ["vaultPath", "mode", "estate_id"])?; Ok(Self { vault_path: text(o, "vaultPath")?, mode: optional_string(o, "mode")?.map(str::to_owned), estate_id: optional_uuid(o, "estate_id")? }) } }
