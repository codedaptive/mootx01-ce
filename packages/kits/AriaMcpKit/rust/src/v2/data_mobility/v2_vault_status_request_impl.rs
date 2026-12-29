//! `impl V2VaultStatusRequest`: decode.

use serving_lib::JsonValue;
use crate::v2::codec::{strict_object, V2DecodeResult};

use super::decode_helpers::text;
use super::V2VaultStatusRequest;

impl V2VaultStatusRequest { pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> { let o = strict_object(value, ["vaultPath"])?; Ok(Self { vault_path: text(o, "vaultPath")? }) } }
