//! Reads the daemon's published manager-lane port file. A valid file is decimal
//! digits and an optional newline, so it is never longer than `MAXIMUM_BYTES`; reading
//! stops one byte past that, so a large or endless file at that path costs moot-mgr at most
//! that many bytes.

use std::fs::File;
use std::io::Read;
use std::path::Path;

/// The namespace for the port file's reader; it has no values.
pub enum ManagerLanePortFile {}

impl ManagerLanePortFile {
    /// Room for a five-digit port with leading zeros and a newline.
    pub const MAXIMUM_BYTES: usize = 16;

    /// The port in `data`: decimal digits and an optional newline, a nonzero u16. More than
    /// `MAXIMUM_BYTES`, empty, zero or anything else is None.
    pub fn port(data: &[u8]) -> Option<u16> {
        if data.len() > Self::MAXIMUM_BYTES {
            return None;
        }
        let digits = data.strip_suffix(b"\n").unwrap_or(data);
        if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
            return None;
        }
        std::str::from_utf8(digits).ok()?.parse().ok().filter(|port| *port != 0)
    }

    /// The port in the file at `path`, reading at most `MAXIMUM_BYTES + 1` bytes. A file
    /// that is absent or cannot be read is None.
    pub fn read(path: &Path) -> Option<u16> {
        let mut data = Vec::new();
        File::open(path).ok()?.take(Self::MAXIMUM_BYTES as u64 + 1).read_to_end(&mut data).ok()?;
        Self::port(&data)
    }
}
