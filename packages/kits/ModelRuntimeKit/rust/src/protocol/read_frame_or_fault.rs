use std::io::Read;
use serde::Deserialize;
use super::{FrameFault, MAXIMUM_FRAME_BYTES};

/// `read_frame_or_eof` with its failure typed: `Ok(None)` at a clean EOF
/// before a length prefix. The parent of a `mootai` child reads its answers
/// through this, so a child that died and a child that answered out of
/// protocol are told apart.
pub fn read_frame_or_fault<T: for<'de> Deserialize<'de>>(
    reader: &mut impl Read,
) -> Result<Option<T>, FrameFault> {
    let mut length = [0_u8; 4];
    match reader.read(&mut length[..1]) {
        Ok(0) => return Ok(None),
        Ok(1) => {}
        Ok(_) => unreachable!("one-byte read returned more than one byte"),
        Err(error) => return Err(FrameFault::PipeEnded(format!("read frame length: {error}"))),
    }
    reader
        .read_exact(&mut length[1..])
        .map_err(|error| FrameFault::PipeEnded(format!("read frame length: {error}")))?;
    let length = u32::from_be_bytes(length) as usize;
    if length == 0 || length > MAXIMUM_FRAME_BYTES {
        return Err(FrameFault::Invalid(format!("invalid frame length {length}")));
    }
    let mut bytes = vec![0_u8; length];
    reader
        .read_exact(&mut bytes)
        .map_err(|error| FrameFault::PipeEnded(format!("read frame body: {error}")))?;
    serde_json::from_slice(&bytes)
        .map(Some)
        .map_err(|error| FrameFault::Invalid(format!("decode frame JSON: {error}")))
}
