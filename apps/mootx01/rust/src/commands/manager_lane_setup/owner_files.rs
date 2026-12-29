//! `OwnerFiles`: the command's production `SetupFiles`.
//!
//! Why `unsafe`: `libc::getuid` is an `extern "C"` function, so Rust marks
//! the call unsafe; it takes no arguments, cannot fail and touches no
//! memory of ours.

use super::read_challenge_file_as::read_challenge_file_as;
use super::setup_files::SetupFiles;
use std::fs::File;
use std::io::{self, Read};
use std::path::PathBuf;

/// The port file and the challenge file, at their paths.
pub struct OwnerFiles {
    pub port: PathBuf,
    pub challenge: PathBuf,
}

impl SetupFiles for OwnerFiles {
    fn read_port(&mut self, limit: usize) -> io::Result<Option<Vec<u8>>> {
        let file = match File::open(&self.port) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            opened => opened?,
        };
        let mut bytes = Vec::new();
        file.take(u64::try_from(limit).unwrap_or(u64::MAX)).read_to_end(&mut bytes)?;
        Ok(Some(bytes))
    }

    fn read_challenge(&mut self, limit: usize) -> io::Result<Vec<u8>> {
        read_challenge_file_as(&self.challenge, current_uid(), limit)
    }
}

/// The real user id of this process: the owner the daemon's challenge file
/// must have.
#[cfg(unix)]
fn current_uid() -> u32 {
    // SAFETY: getuid has no arguments and no failure case (POSIX).
    unsafe { libc::getuid() }
}

/// Windows has no uid; `read_challenge_file_as` does not read it there.
#[cfg(windows)]
fn current_uid() -> u32 {
    0
}
