use super::*;
use crate::core::merge::strip_bom;

pub(super) fn parse_settings(bytes: &[u8]) -> Result<Value, String> {
    let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
    serde_json::from_str(strip_bom(text)).map_err(|e| e.to_string())
}
