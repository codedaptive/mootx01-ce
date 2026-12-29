//! commands/models/copy_capped.rs — a copy that refuses past its byte cap.

use std::io::Read;

/// Copy `reader` to `writer`, refusing once more than `cap` bytes arrive:
/// the bound is counted here, so it holds whatever the producer does. Returns
/// the bytes copied.
pub fn copy_capped(reader: &mut impl Read, writer: &mut impl std::io::Write, cap: u64) -> Result<u64, String> {
    let mut buffer = vec![0u8; 1 << 20];
    let mut total = 0u64;
    loop {
        let n = reader.read(&mut buffer).map_err(|e| format!("the transfer failed: {e}"))?;
        if n == 0 { return Ok(total); }
        total += n as u64;
        if total > cap { return Err(format!("the transfer passed its cap of {cap} bytes")); }
        writer.write_all(&buffer[..n]).map_err(|e| format!("the download could not be written: {e}"))?;
    }
}
