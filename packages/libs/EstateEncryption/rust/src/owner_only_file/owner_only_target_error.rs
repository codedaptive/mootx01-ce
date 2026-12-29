//! The typed refusal of `OwnerOnlyTarget::open` and `restrict`, so a caller
//! tells a missing entry, a redirected path, another account's entry and a
//! volume without access lists apart without reading the text. Compiled on
//! every target so its decisions are unit-tested on any host; only Windows
//! builds return it. Its impls are one per file: `display`, `error` and
//! `into_io_error`.

use std::io;

mod display;
mod error;
mod into_io_error;

/// Why an existing file or folder cannot be made owner-only.
#[derive(Debug)]
pub enum OwnerOnlyTargetError {
    /// Nothing exists at the path, or a folder on the way to it is missing.
    Missing,
    /// The entry is a link, a placeholder (any reparse point) or is reached
    /// through one: the path the handle reports is not the path named; or
    /// it has more than one hard link (a name in the estate folder for a file
    /// kept elsewhere).
    Redirected,
    /// The entry's owner is not the user this process runs as.
    NotOwnedByCurrentUser,
    /// The entry's volume keeps no access lists (FAT, exFAT), so a list
    /// written onto it would be silently dropped.
    NoAccessLists,
    /// A call failed; the error's text names the call and the OS error. The
    /// `CreateFileW` in `open` keeps the OS error's kind; other call failures
    /// are `Other`.
    Io(io::Error),
}
