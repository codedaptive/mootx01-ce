//! Fills a buffer from the OS CSPRNG.

#[cfg(windows)]
use crate::windows_ffi;

/// Fill `buffer` from the OS CSPRNG, std-only (K-10): `/dev/urandom` on
/// unix, `SystemFunction036` (RtlGenRandom, advapi32) on Windows. No crate is
/// taken for this; the crate's one dependency is rusqlite (SPEC § 3).
pub(crate) fn getrandom_bytes(buffer: &mut [u8]) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::io::Read as _;
        let mut source = std::fs::File::open("/dev/urandom")
            .map_err(|e| format!("open /dev/urandom: {e}"))?;
        source
            .read_exact(buffer)
            .map_err(|e| format!("read /dev/urandom: {e}"))
    }
    #[cfg(windows)]
    {
        windows_ffi::rtl_gen_random(buffer)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = buffer;
        Err("no OS random source is wired for this platform".to_string())
    }
}
