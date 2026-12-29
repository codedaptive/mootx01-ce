//! `impl V2PalaceImportRequest`: decode.

use serving_lib::JsonValue;
use crate::v2::codec::{optional_string, optional_uuid, strict_object, V2DecodeResult, V2InvalidArgument};

use super::decode_helpers::{text, topics_mode};
use super::{V2ImportMode, V2PalaceImportRequest};

impl V2PalaceImportRequest {
    pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let o = strict_object(value, ["palace_path", "mode", "estate_id", "topics"])?;
        // Case-insensitive and whitespace-tolerant ("FOREGROUND ", "Background", etc.):
        // trimmed, then lowercased before matching.
        let mode = match optional_string(o, "mode")?.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
            None => None,
            Some("foreground") => Some(V2ImportMode::Foreground),
            Some("background") => Some(V2ImportMode::Background),
            Some(_) => return Err(V2InvalidArgument::new("$.mode", "mode must be foreground or background.")),
        };
        Ok(Self { palace_path: text(o, "palace_path")?, mode, estate_id: optional_uuid(o, "estate_id")?, topics: topics_mode(o)? })
    }
}
