// codechi:test zit
//! `read_line` when the receive-timeout re-arm or the nonblocking switch is refused.

use std::io::{Cursor, ErrorKind, Read};
use std::time::{Duration, Instant};

use crate::control_channel::read_deadline::ReadDeadline;
use crate::control_channel::read_line::read_line;

/// Holds part of a line from a peer that is still connected. Once the bytes are
/// read, the next read fails as the stream's mode decides: WouldBlock when
/// nonblocking, TimedOut when a receive timeout is armed. A blocking read with
/// no timeout armed would wait forever on a real socket; here it counts an
/// unbounded wait and fails TimedOut, so the test cannot hang.
#[cfg(unix)]
struct ControlledStream {
    bytes: Cursor<Vec<u8>>,
    rearm_ok: bool,
    nonblocking_ok: bool,
    timeout_armed: std::cell::Cell<bool>,
    nonblocking: std::cell::Cell<bool>,
    reads: usize,
    unbounded_waits: usize,
}

#[cfg(unix)]
impl ControlledStream {
    fn partial_line(rearm_ok: bool, nonblocking_ok: bool) -> Self {
        ControlledStream {
            bytes: Cursor::new(b"/api/control/monitoring/of".to_vec()),
            rearm_ok,
            nonblocking_ok,
            timeout_armed: std::cell::Cell::new(false),
            nonblocking: std::cell::Cell::new(false),
            reads: 0,
            unbounded_waits: 0,
        }
    }
}

#[cfg(unix)]
impl ReadDeadline for ControlledStream {
    fn rearm(&self, _remaining: Duration) -> std::io::Result<()> {
        if !self.rearm_ok {
            return Err(ErrorKind::InvalidInput.into());
        }
        self.timeout_armed.set(true);
        Ok(())
    }

    fn make_nonblocking(&self) -> std::io::Result<()> {
        if !self.nonblocking_ok {
            return Err(ErrorKind::Unsupported.into());
        }
        self.nonblocking.set(true);
        Ok(())
    }
}

#[cfg(unix)]
impl Read for ControlledStream {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        self.reads += 1;
        let n = self.bytes.read(buffer)?;
        if n != 0 {
            return Ok(n);
        }
        if self.nonblocking.get() {
            return Err(ErrorKind::WouldBlock.into());
        }
        if !self.timeout_armed.get() {
            self.unbounded_waits += 1;
        }
        Err(ErrorKind::TimedOut.into())
    }
}

#[cfg(unix)]
#[test]
fn refused_rearm_reads_only_buffered_bytes_and_drops_a_partial_line() {
    let mut stream = ControlledStream::partial_line(false, true);
    let started = Instant::now();
    let line = read_line(&mut stream, started + Duration::from_secs(30));
    assert!(line.is_none());
    assert_eq!(stream.unbounded_waits, 0, "a refused re-arm must not leave a read that can wait unbounded");
    assert!(started.elapsed() < Duration::from_secs(1));
}

#[cfg(unix)]
#[test]
fn failed_nonblocking_switch_drops_the_request_without_reading() {
    let mut stream = ControlledStream::partial_line(false, false);
    let started = Instant::now();
    let line = read_line(&mut stream, started + Duration::from_secs(30));
    assert!(line.is_none());
    assert_eq!(stream.unbounded_waits, 0, "a failed nonblocking switch must not leave a read that can wait unbounded");
    assert_eq!(stream.reads, 0, "a failed switch on the first hook call must drop the request unread");
    assert!(started.elapsed() < Duration::from_secs(1));
}
