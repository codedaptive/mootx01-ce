//! `SetupFiles`: the two daemon files `mootx01 manager-lane setup` reads.
//!
//! No test file of its own: a trait; manager_lane_setup_tests.rs drives the
//! command through a fake of it.

use std::io;

/// The setup-control port file and the setup challenge file.
pub trait SetupFiles {
    /// At most `limit` bytes of `manager-lane-setup.port`; `None` when the
    /// file does not exist.
    fn read_port(&mut self, limit: usize) -> io::Result<Option<Vec<u8>>>;
    /// The bytes of `manager-lane-setup.challenge`; an error when it is not
    /// this user's own regular file or holds more than `limit` bytes.
    fn read_challenge(&mut self, limit: usize) -> io::Result<Vec<u8>>;
}
