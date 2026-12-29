//! `SetupTerminal`: where `mootx01 manager-lane setup` shows the setup code.
//!
//! No test file of its own: a trait; manager_lane_setup_tests.rs drives the
//! command through a fake of it.

use std::io;

/// The controlling terminal, the only place the setup code is written.
pub trait SetupTerminal {
    /// Opens the terminal for writing; an error when there is none.
    fn open(&mut self) -> io::Result<()>;
    /// Writes `text` to the opened terminal.
    fn write(&mut self, text: &str) -> io::Result<()>;
}
