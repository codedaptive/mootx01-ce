//! The reader fakes the `read_line_with_deadline` tests drive (stalled, delayed, tripwire and
//! interrupted reads), and the stalled-read check built on the stalled one.

use std::io::{Cursor, ErrorKind, Read};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use crate::control_channel::read_line_with_deadline::read_line_with_deadline;

/// Exhaust the prefix, then wait for the test to release the read by
/// dropping its sender. No timeout is supplied by the reader itself.
struct StalledReader {
    prefix: Cursor<Vec<u8>>,
    release: mpsc::Receiver<()>,
}

impl Read for StalledReader {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        let n = self.prefix.read(buffer)?;
        if n != 0 {
            return Ok(n);
        }
        let _ = self.release.recv();
        Ok(0)
    }
}

pub(crate) fn assert_stalled_read_times_out(prefix: &[u8]) {
    let (release, blocked) = mpsc::channel();
    let reader = StalledReader {
        prefix: Cursor::new(prefix.to_vec()),
        release: blocked,
    };
    let (finished, result) = mpsc::channel();
    let started = Instant::now();
    // The outer watchdog turns an unbounded implementation into a test
    // failure; releasing the reader afterwards also lets its thread exit.
    let worker = std::thread::spawn(move || {
        let response = read_line_with_deadline(
            reader,
            Instant::now() + Duration::from_millis(150),
        );
        let _ = finished.send(response.is_none());
    });
    let outcome = result.recv_timeout(Duration::from_millis(800));
    let elapsed = started.elapsed();
    assert!(
        outcome.expect("deadline reader must return before the 800 ms watchdog"),
        "a stalled request must be dropped, not returned as a partial line"
    );
    assert!(elapsed < Duration::from_secs(1), "deadline took {elapsed:?}");
    drop(release);
    worker.join().expect("watchdog worker must exit after release");
}

pub(crate) struct DelayedReader {
    pub(crate) ready_at: Instant,
    pub(crate) bytes: Cursor<Vec<u8>>,
}

impl Read for DelayedReader {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        std::thread::sleep(self.ready_at.saturating_duration_since(Instant::now()));
        self.bytes.read(buffer)
    }
}

/// Serves `first` on the first read (it must fit one read). Every later read
/// is a tripwire: it is reported on `later_reads` and fails, so it returns at
/// once instead of blocking. The worker drops the reader when it finishes,
/// which closes `later_reads`.
pub(crate) struct TripwireReader {
    pub(crate) first: Option<Vec<u8>>,
    pub(crate) later_reads: mpsc::Sender<()>,
}

impl Read for TripwireReader {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        if let Some(bytes) = self.first.take() {
            buffer[..bytes.len()].copy_from_slice(&bytes);
            return Ok(bytes.len());
        }
        let _ = self.later_reads.send(());
        Err(ErrorKind::Other.into())
    }
}

pub(crate) struct InterruptedReader {
    pub(crate) interruptions_left: usize,
    pub(crate) bytes: Cursor<Vec<u8>>,
}

impl Read for InterruptedReader {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        if self.interruptions_left != 0 {
            self.interruptions_left -= 1;
            return Err(ErrorKind::Interrupted.into());
        }
        self.bytes.read(buffer)
    }
}
