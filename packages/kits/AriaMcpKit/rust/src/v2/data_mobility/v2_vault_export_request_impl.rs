//! `impl V2VaultExportRequest`: decode.

use serving_lib::JsonValue;
use crate::v2::codec::{optional_string, optional_uuid, strict_object, V2DecodeResult};

use super::decode_helpers::text;
use super::V2VaultExportRequest;

impl V2VaultExportRequest { pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> { let o = strict_object(value, ["vaultPath", "scope", "estate_id"])?; Ok(Self { vault_path: text(o, "vaultPath")?, scope: optional_string(o, "scope")?.map(str::to_owned), estate_id: optional_uuid(o, "estate_id")? }) } }
