//! Bounds-checked little-endian reads over sidecar bytes.

use super::*;

// ── Little-endian read helpers ────────────────────────────────────────────

pub(super) fn check_bounds(
    data: &[u8], pos: usize, len: usize, ctx: &str,
) -> Result<(), SynapseKitError> {
    if pos + len > data.len() {
        Err(SynapseKitError::DecodingFailure(format!(
            "ResidentArrayStore: truncated at {ctx} (pos={pos}, need={len}, have={})",
            data.len()
        )))
    } else {
        Ok(())
    }
}

pub(super) fn read_le_u16(data: &[u8], pos: usize) -> Result<u16, SynapseKitError> {
    check_bounds(data, pos, 2, "u16")?;
    Ok(u16::from_le_bytes([data[pos], data[pos + 1]]))
}
pub(super) fn read_le_u32(data: &[u8], pos: usize) -> Result<u32, SynapseKitError> {
    check_bounds(data, pos, 4, "u32")?;
    Ok(u32::from_le_bytes(data[pos..pos + 4].try_into().unwrap()))
}
pub(super) fn read_le_i64(data: &[u8], pos: usize) -> Result<i64, SynapseKitError> {
    check_bounds(data, pos, 8, "i64")?;
    Ok(i64::from_le_bytes(data[pos..pos + 8].try_into().unwrap()))
}

pub(super) fn read_le_u64(data: &[u8], pos: usize) -> Result<u64, SynapseKitError> {
    check_bounds(data, pos, 8, "u64")?;
    Ok(u64::from_le_bytes(data[pos..pos + 8].try_into().unwrap()))
}
pub(super) fn read_utf8_string(data: &[u8], pos: usize) -> Result<String, SynapseKitError> {
    let len = read_le_u32(data, pos)? as usize;
    check_bounds(data, pos + 4, len, "string body")?;
    String::from_utf8(data[pos + 4..pos + 4 + len].to_vec())
        .map_err(|e| SynapseKitError::DecodingFailure(
            format!("ResidentArrayStore: invalid UTF-8: {e}")
        ))
}
