//! `impl V2VaultReconcileRequest`: decode.

use serving_lib::JsonValue;
use crate::v2::codec::{optional_bool, optional_uuid, strict_object, V2DecodeResult};

use super::decode_helpers::text;
use super::V2VaultReconcileRequest;

impl V2VaultReconcileRequest { pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> { let o = strict_object(value, ["vaultPath", "apply", "estate_id"])?; Ok(Self { vault_path: text(o, "vaultPath")?, apply: optional_bool(o, "apply")?, estate_id: optional_uuid(o, "estate_id")? }) } }
