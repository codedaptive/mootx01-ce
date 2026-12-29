//! Reads one CRLF- or LF-terminated line of a lane reply's head or chunk framing, within a
//! byte budget.

use std::io::{BufRead, Read};

use super::manager_lane_transport_error::ManagerLaneTransportError;

/// One line without its terminator, taking at most `*budget` bytes (terminator included)
/// and charging what it took. A line that does not end within the budget, an EOF before
/// the terminator, or a read error is `Io`.
pub(super) fn read_capped_line<R: BufRead>(reader: &mut R, budget: &mut u64) -> Result<Vec<u8>, ManagerLaneTransportError> {
    let mut line = Vec::new();
    let taken = reader.take(*budget).read_until(b'\n', &mut line).map_err(|_| ManagerLaneTransportError::Io)?;
    *budget -= taken as u64;
    if line.pop() != Some(b'\n') {
        return Err(ManagerLaneTransportError::Io);
    }
    if line.last() == Some(&b'\r') {
        line.pop();
    }
    Ok(line)
}
