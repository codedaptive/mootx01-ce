use std::io::{self, Write};
use serde::Serialize;
use super::MAXIMUM_FRAME_BYTES;

/// Write `value` as one big-endian length-prefixed JSON frame and flush it;
/// an empty or oversized encoding is refused unwritten.
pub fn write_frame<T: Serialize>(writer: &mut impl Write, value: &T) -> Result<(), String> {
    let bytes = serde_json::to_vec(value).map_err(|error| format!("encode frame JSON: {error}"))?;
    if bytes.is_empty() || bytes.len() > MAXIMUM_FRAME_BYTES {
        return Err(format!("invalid encoded frame length {}", bytes.len()));
    }
    let length = u32::try_from(bytes.len())
        .map_err(|_| format!("encoded frame is too large: {}", bytes.len()))?;
    writer
        .write_all(&length.to_be_bytes())
        .and_then(|_| writer.write_all(&bytes))
        .and_then(|_| writer.flush())
        .map_err(|error: io::Error| format!("write frame: {error}"))
}
