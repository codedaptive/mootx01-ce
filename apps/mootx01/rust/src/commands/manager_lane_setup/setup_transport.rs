//! `SetupTransport`: how `mootx01 manager-lane setup` calls the daemon's
//! setup-control port.
//!
//! No test file of its own: a trait; manager_lane_setup_tests.rs drives the
//! command through a fake of it.

use std::io;

/// One HTTP POST to the setup-control port on 127.0.0.1.
pub trait SetupTransport {
    /// POSTs `body` to `path` on `127.0.0.1:<port>` and returns the reply's
    /// status and body.
    fn post(&mut self, port: u16, path: &str, body: &[u8]) -> io::Result<(u16, Vec<u8>)>;
}
