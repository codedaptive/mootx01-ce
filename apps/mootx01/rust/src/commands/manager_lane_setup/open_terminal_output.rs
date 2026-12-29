//! `open_terminal_output`: the controlling terminal, opened for writing only.
//!
//! No unit test file: it opens the real controlling terminal (`/dev/tty`,
//! Windows `CONOUT$`); the command's tests use a fake terminal.

use std::fs::{File, OpenOptions};
use std::io;

/// Open the controlling terminal for writing only, for output that must
/// reach the person at the terminal and nothing else (not stdout, not
/// stderr). A process with no controlling terminal gets a `NotConnected`
/// error.
#[cfg(unix)]
pub(super) fn open_terminal_output() -> io::Result<File> {
    OpenOptions::new().write(true).open("/dev/tty").map_err(|_| no_terminal_output())
}

/// Open the console screen buffer for writing. `CONOUT$` names the
/// console's active screen buffer, the text the console shows, whatever
/// stdout and stderr are redirected to. With no console attached the open
/// fails.
#[cfg(windows)]
pub(super) fn open_terminal_output() -> io::Result<File> {
    OpenOptions::new().write(true).open("CONOUT$").map_err(|_| no_terminal_output())
}

/// The error `open_terminal_output` gives when no terminal can be opened.
fn no_terminal_output() -> io::Error {
    io::Error::new(io::ErrorKind::NotConnected, "no controlling terminal is available")
}
