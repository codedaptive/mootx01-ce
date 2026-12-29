//! `ManagerLaneSetupError`: why `mootx01 manager-lane setup` showed no code.
//!
//! No test file of its own: manager_lane_setup_tests.rs checks the messages
//! the command prints and that none carries a challenge or a code.

use std::fmt;

/// Each refusal of the command. None holds a challenge, a code or an
/// underlying error's text (a transport error can quote what it sent), so
/// neither `Display` nor `Debug` can show a secret.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManagerLaneSetupError {
    /// No controlling terminal could be opened; nothing else was tried.
    NoTerminal,
    /// `manager-lane-setup.port` does not exist.
    NotRunning,
    /// `manager-lane-setup.port` exists but could not be read.
    PortFileUnreadable,
    /// `manager-lane-setup.port` does not hold a port.
    PortFileMalformed,
    /// The setup-control port did not answer, or answered something that is not HTTP.
    Unreachable,
    /// The challenge request was answered with `status`, not 204.
    ChallengeRefused { status: u16 },
    /// The challenge file is missing, not this user's own regular file, too
    /// large, or not a challenge.
    ChallengeFileUnreadable,
    /// The open request was answered with `status`, not 200.
    OpenRefused { status: u16 },
    /// The open reply held no setup code.
    MalformedReply,
    /// The code could not be written to the terminal.
    TerminalWrite,
}

impl fmt::Display for ManagerLaneSetupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoTerminal => f.write_str(
                "no controlling terminal is available; the setup code is shown only on a terminal, so no setup window was opened",
            ),
            Self::NotRunning => f.write_str("the manager lane is not running; no setup window was opened"),
            Self::PortFileUnreadable => f.write_str("the setup-control port file could not be read"),
            Self::PortFileMalformed => f.write_str("the setup-control port file does not hold a port"),
            Self::Unreachable => f.write_str("the daemon's setup-control port did not answer"),
            Self::ChallengeRefused { status } => write!(f, "the daemon refused to issue a setup challenge (HTTP {status})"),
            Self::ChallengeFileUnreadable => f.write_str("the setup challenge file could not be read as this user's own file"),
            Self::OpenRefused { status } => write!(f, "the daemon refused to open a setup window (HTTP {status})"),
            Self::MalformedReply => f.write_str("the daemon's reply held no setup code"),
            Self::TerminalWrite => {
                f.write_str("the setup code could not be written to the terminal; run the command again for a new one")
            }
        }
    }
}
