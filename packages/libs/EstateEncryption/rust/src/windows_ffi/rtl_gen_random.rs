//! RtlGenRandom, the Windows random source, called through FFI (`unsafe`).

use super::RtlGenRandom;

/// Fill `buffer` from RtlGenRandom. It takes a `u32` length, so the
/// buffer is filled in chunks; key buffers are 32 bytes.
pub(crate) fn rtl_gen_random(buffer: &mut [u8]) -> Result<(), String> {
    for chunk in buffer.chunks_mut(u32::MAX as usize) {
        // SAFETY: the pointer and length describe a live, writable slice.
        let ok = unsafe { RtlGenRandom(chunk.as_mut_ptr(), chunk.len() as u32) };
        if ok == 0 {
            return Err("SystemFunction036 (RtlGenRandom) failed".to_string());
        }
    }
    Ok(())
}
