//! `run_manager_lane_setup`: the steps of `mootx01 manager-lane setup`,
//! over its three seams.
//!
//! The command's tests are commands/manager_lane_setup_tests.rs, wired from
//! manager_lane_setup.rs, the module these seams are re-exported from;
//! run_manager_lane_setup_tests.rs covers the port and code filters.

use super::manager_lane_setup_error::ManagerLaneSetupError;
use super::setup_files::SetupFiles;
use super::setup_terminal::SetupTerminal;
use super::setup_transport::SetupTransport;
use crate::community::manager_lane::SetupControlRouter;
use std::io::Write;

/// At most this many bytes of the port file are read (five digits and a
/// newline need six).
const PORT_READ_LIMIT: usize = 16;
/// A challenge is 43 base64url characters; a larger file is not one.
const CHALLENGE_READ_LIMIT: usize = 64;
/// The longest setup code accepted from the daemon (the gate's are 10).
const CODE_MAXIMUM_LENGTH: usize = 32;
/// The line after the code on the terminal.
const INSTRUCTION: &str = "Enter this code in moot-mgr within 5 minutes to set the manager password.";

/// Opens the controlling terminal first; with none, refuses before any
/// file read or call. Then reads the setup-control port, asks for a
/// challenge, reads the challenge file, presents it, and writes the code
/// and one instruction line to the terminal.
///
/// The code goes to the terminal only: nothing is ever written to `stdout`,
/// which is taken so a caller's tests can show it stays empty. A refusal
/// writes one line, `mootx01 manager-lane setup: <message>.`, to `stderr`.
/// No message carries a challenge, a code or an underlying error's text.
pub fn run_manager_lane_setup(
    terminal: &mut dyn SetupTerminal,
    files: &mut dyn SetupFiles,
    transport: &mut dyn SetupTransport,
    _stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> Result<(), ManagerLaneSetupError> {
    let result = open_window(terminal, files, transport);
    if let Err(error) = result {
        // A refusal that cannot be shown is still the result returned.
        let _ = writeln!(stderr, "mootx01 manager-lane setup: {error}.");
    }
    result
}

fn open_window(
    terminal: &mut dyn SetupTerminal,
    files: &mut dyn SetupFiles,
    transport: &mut dyn SetupTransport,
) -> Result<(), ManagerLaneSetupError> {
    terminal.open().map_err(|_| ManagerLaneSetupError::NoTerminal)?;
    let port_text = files
        .read_port(PORT_READ_LIMIT)
        .map_err(|_| ManagerLaneSetupError::PortFileUnreadable)?
        .ok_or(ManagerLaneSetupError::NotRunning)?;
    let port = parse_port(&port_text).ok_or(ManagerLaneSetupError::PortFileMalformed)?;
    let (status, _) = transport
        .post(port, SetupControlRouter::CHALLENGE_PATH, b"")
        .map_err(|_| ManagerLaneSetupError::Unreachable)?;
    if status != 204 {
        return Err(ManagerLaneSetupError::ChallengeRefused { status });
    }
    let challenge = files
        .read_challenge(CHALLENGE_READ_LIMIT)
        .map_err(|_| ManagerLaneSetupError::ChallengeFileUnreadable)?;
    let challenge = std::str::from_utf8(&challenge)
        .ok()
        .filter(|text| !text.is_empty() && text.bytes().all(is_base64url_byte))
        .ok_or(ManagerLaneSetupError::ChallengeFileUnreadable)?;
    // The value holds only base64url characters, so it needs no JSON escaping.
    let body = format!("{{\"challenge\":\"{challenge}\"}}");
    let (status, reply) = transport
        .post(port, SetupControlRouter::OPEN_PATH, body.as_bytes())
        .map_err(|_| ManagerLaneSetupError::Unreachable)?;
    if status != 200 {
        return Err(ManagerLaneSetupError::OpenRefused { status });
    }
    let code = setup_code(&reply).ok_or(ManagerLaneSetupError::MalformedReply)?;
    terminal
        .write(&format!("Manager lane setup code: {code}\n{INSTRUCTION}\n"))
        .map_err(|_| ManagerLaneSetupError::TerminalWrite)
}

/// The port the file names: one to five ASCII digits, an optional final
/// newline, a value in 1..=65535.
fn parse_port(text: &[u8]) -> Option<u16> {
    let digits = text.strip_suffix(b"\n").unwrap_or(text);
    if !(1..=5).contains(&digits.len()) || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(digits).ok()?.parse().ok().filter(|port| *port != 0)
}

/// The reply's `code` when it is 1 to `CODE_MAXIMUM_LENGTH` ASCII letters
/// and digits: anything else could carry terminal control bytes.
fn setup_code(reply: &[u8]) -> Option<String> {
    let value: serde_json::Value = serde_json::from_slice(reply).ok()?;
    let code = value.get("code")?.as_str()?;
    ((1..=CODE_MAXIMUM_LENGTH).contains(&code.len()) && code.bytes().all(|byte| byte.is_ascii_alphanumeric()))
        .then(|| code.to_owned())
}

fn is_base64url_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_'
}

#[cfg(test)] #[path = "run_manager_lane_setup_tests.rs"] mod tests;
