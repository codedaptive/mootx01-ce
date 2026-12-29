use std::fs::File;
use std::io::Read;
use std::path::Path;
use sha2::{Digest, Sha256};

/// The streamed sha256 of the file at `path`, refusing a file that holds more
/// than `limit` bytes while it is read.
pub fn streamed_sha256(path: &Path, limit: i64) -> Result<String, String> {
    let mut input = File::open(path).map_err(|_| "unreadable".to_string())?;
    let mut hash = Sha256::new();
    let mut count = 0i64;
    let mut buffer = vec![0u8; 1 << 20];
    loop {
        let n = input.read(&mut buffer).map_err(|_| "unreadable".to_string())?;
        if n == 0 { break; }
        count += n as i64;
        // The file grew past its pin while it was read.
        if count > limit { return Err("grew past its pinned size".into()); }
        hash.update(&buffer[..n]);
    }
    Ok(hash.finalize().iter().map(|b| format!("{b:02x}")).collect())
}
