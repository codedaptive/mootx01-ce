use std::io::Read;
use serde::Deserialize;
use super::MAXIMUM_FRAME_BYTES;

/// Read one big-endian length-prefixed JSON value. A fixed frame ceiling makes
/// corrupted or hostile worker output fail closed before allocation.
pub fn read_frame<T: for<'de> Deserialize<'de>>(reader: &mut impl Read) -> Result<T, String> {
    let mut length = [0_u8; 4];
    reader
        .read_exact(&mut length)
        .map_err(|error| format!("read frame length: {error}"))?;
    let length = u32::from_be_bytes(length) as usize;
    if length == 0 || length > MAXIMUM_FRAME_BYTES {
        return Err(format!("invalid frame length {length}"));
    }
    let mut bytes = vec![0_u8; length];
    reader
        .read_exact(&mut bytes)
        .map_err(|error| format!("read frame body: {error}"))?;
    serde_json::from_slice(&bytes).map_err(|error| format!("decode frame JSON: {error}"))
}
