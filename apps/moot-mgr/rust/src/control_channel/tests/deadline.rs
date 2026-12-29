// codechi:test zit
//! `read_line_with_deadline`: stalls, delays, the cap, EOF, non-UTF-8 lines and retries.
//! The reader fakes are in `support/reader_fakes.rs`, imported through `support.rs`.

use std::io::Cursor;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use super::support::{
    assert_stalled_read_times_out, DelayedReader, InterruptedReader, TripwireReader,
};
use crate::control_channel::max_request_bytes::MAX_REQUEST_BYTES;
use crate::control_channel::read_line_with_deadline::read_line_with_deadline;

#[test]
fn deadline_drops_a_reader_blocked_before_any_bytes() {
    assert_stalled_read_times_out(b"");
}

#[test]
fn deadline_drops_a_partial_line_then_stall() {
    assert_stalled_read_times_out(b"/api/control/monitoring/on");
}

#[test]
fn deadline_returns_a_delayed_line_and_its_reader() {
    let started = Instant::now();
    let bytes = b"/api/control/monitoring/on\n".to_vec();
    let length = bytes.len();
    let reader = DelayedReader {
        ready_at: started + Duration::from_millis(30),
        bytes: Cursor::new(bytes),
    };
    let (line, reader) = read_line_with_deadline(
        reader,
        started + Duration::from_millis(500),
    ).expect("a line arriving within the deadline must be returned");
    assert_eq!(line, "/api/control/monitoring/on");
    assert_eq!(reader.bytes.position(), length as u64);
    assert!(started.elapsed() < Duration::from_millis(500));
}

#[test]
fn deadline_drops_over_cap_input_without_a_newline() {
    let reader = Cursor::new(vec![b'x'; MAX_REQUEST_BYTES + 1]);
    assert!(read_line_with_deadline(
        reader,
        Instant::now() + Duration::from_millis(500),
    ).is_none());
}

#[test]
fn deadline_returns_bytes_at_eof_without_a_newline() {
    let (line, reader) = read_line_with_deadline(
        Cursor::new(b"unterminated".to_vec()),
        Instant::now() + Duration::from_millis(500),
    ).expect("EOF with bytes must return the line");
    assert_eq!(line, "unterminated");
    assert_eq!(reader.position(), 12);
}

#[test]
fn deadline_drops_empty_eof() {
    assert!(read_line_with_deadline(
        Cursor::new(Vec::<u8>::new()),
        Instant::now() + Duration::from_millis(500),
    ).is_none());
}

/// The first newline ends the line; the bytes after it are not part of it.
#[test]
fn deadline_stops_at_first_newline() {
    let (line, _) = read_line_with_deadline(
        Cursor::new(b"first\nsecond\n".to_vec()),
        Instant::now() + Duration::from_millis(500),
    ).expect("the first newline must finish the line");
    assert_eq!(line, "first");
}

/// K-565 (Swift `ControlChannel.readLine` parity): a newline-terminated line
/// that is not valid UTF-8 is dropped, not decoded with U+FFFD.
///
/// The tripwire proves the strict decode drops the line at its newline. The
/// reader serves `first\xff\n` in one read and reports any read after it.
/// Every read returns at once and the 30 s deadline is far beyond the run,
/// so the deadline is not what ends the request. `None` with the reader
/// dropped and no later read means the decision was made at the newline,
/// without reading on and without waiting.
#[test]
fn deadline_drops_a_non_utf8_line() {
    let generous = Duration::from_secs(30);
    let (tripwire, later_reads) = mpsc::channel();
    let reader = TripwireReader {
        first: Some(b"first\xff\n".to_vec()),
        later_reads: tripwire,
    };
    let result = read_line_with_deadline(reader, Instant::now() + generous);
    assert!(
        result.is_none(),
        "a non-UTF-8 line must be dropped, got {:?}",
        result.as_ref().map(|(line, _)| line)
    );
    // A later read is queued before the worker drops the reader, so the first
    // event on the channel is that read if one happened, and otherwise the
    // disconnect. The wait only bounds a worker that never finishes.
    assert_eq!(
        later_reads.recv_timeout(generous),
        Err(mpsc::RecvTimeoutError::Disconnected),
        "the worker must drop the reader after its one read: Ok is a read past \
         the newline, Timeout a worker that never finished"
    );
}

/// K-565 (Swift `ControlChannel.readLine` parity): an unterminated line at EOF that is not valid UTF-8 is dropped, not decoded with U+FFFD.
#[test]
fn deadline_drops_non_utf8_bytes_at_eof() {
    let result = read_line_with_deadline(
        Cursor::new(b"unterminated\xff".to_vec()),
        Instant::now() + Duration::from_millis(500),
    );
    assert!(
        result.is_none(),
        "non-UTF-8 bytes at EOF must be dropped, got {:?}",
        result.as_ref().map(|(line, _)| line)
    );
}

#[test]
fn deadline_retries_interrupted_reads() {
    let reader = InterruptedReader {
        interruptions_left: 2,
        bytes: Cursor::new(b"ready\n".to_vec()),
    };
    let (line, reader) = read_line_with_deadline(
        reader,
        Instant::now() + Duration::from_millis(500),
    ).expect("Interrupted must retry the read");
    assert_eq!(line, "ready");
    assert_eq!(reader.interruptions_left, 0);
}

#[test]
fn deadline_drops_a_line_when_no_budget_remains() {
    assert!(read_line_with_deadline(
        Cursor::new(b"ready\n".to_vec()),
        Instant::now(),
    ).is_none());
}
