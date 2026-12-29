//! commands/manager_lane_setup.rs: `mootx01 manager-lane setup` (Rust only).
//!
//! Opens a manager lane setup window through the daemon's setup-control
//! port and shows its code on the controlling terminal only. The steps are
//! `run_manager_lane_setup`, over three seams (`SetupTerminal`,
//! `SetupFiles`, `SetupTransport`); `run` gives it the real terminal, the
//! daemon's files and a loopback HTTP client.

mod controlling_terminal;
mod loopback_transport;
mod manager_lane_setup_error;
mod open_terminal_output;
pub(crate) mod owner_files;
pub(crate) mod read_challenge_file_as;
mod run_manager_lane_setup;
mod setup_files;
mod setup_terminal;
mod setup_transport;

pub use manager_lane_setup_error::ManagerLaneSetupError;
pub use run_manager_lane_setup::run_manager_lane_setup;
pub use setup_files::SetupFiles;
pub use setup_terminal::SetupTerminal;
pub use setup_transport::SetupTransport;

use crate::community::community_layout_dir::community_layout_dir;
use crate::community::manager_lane::{SetupChallenge, SETUP_CONTROL_PORT_FILE_NAME};
use controlling_terminal::ControllingTerminal;
use genius_locus_kit::EstateCatalog;
use loopback_transport::LoopbackTransport;
use owner_files::OwnerFiles;
use std::io;
use std::process::ExitCode;

/// Runs the command: `manager-lane-setup.port` from the configuration
/// directory, `manager-lane-setup.challenge` from the community-daemon
/// folder. Exit 0 when the code was written to the terminal, 1 on every
/// refusal (its one line is on stderr). Nothing is written to stdout.
pub fn run() -> ExitCode {
    let mut files = OwnerFiles {
        port: EstateCatalog::configuration_directory().join(SETUP_CONTROL_PORT_FILE_NAME),
        challenge: community_layout_dir().join(SetupChallenge::FILE_NAME),
    };
    let result = run_manager_lane_setup(
        &mut ControllingTerminal::default(),
        &mut files,
        &mut LoopbackTransport,
        &mut io::stdout(),
        &mut io::stderr(),
    );
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::from(1),
    }
}

#[cfg(test)] #[path = "manager_lane_setup_tests.rs"] mod tests;
