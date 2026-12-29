//! `ControllingTerminal`: the command's production `SetupTerminal`.
//!
//! No unit test file: it opens the real controlling terminal (`/dev/tty`,
//! Windows `CONOUT$`); the command's tests use a fake terminal.

use super::open_terminal_output::open_terminal_output;
use super::setup_terminal::SetupTerminal;
use std::fs::File;
use std::io::{self, Write};

/// The controlling terminal, opened for writing only.
#[derive(Default)]
pub(super) struct ControllingTerminal {
    output: Option<File>,
}

impl SetupTerminal for ControllingTerminal {
    fn open(&mut self) -> io::Result<()> {
        self.output = Some(open_terminal_output()?);
        Ok(())
    }

    fn write(&mut self, text: &str) -> io::Result<()> {
        let output = self.output.as_mut().ok_or_else(|| io::Error::from(io::ErrorKind::NotConnected))?;
        output.write_all(text.as_bytes())?;
        output.flush()
    }
}
