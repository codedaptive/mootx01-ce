//! `ReadDeadline` for the interprocess `Stream`.

use std::time::Duration;

use interprocess::local_socket::prelude::*;
use interprocess::local_socket::Stream;

use super::read_deadline::ReadDeadline;

#[cfg(unix)]
impl ReadDeadline for Stream {
    fn rearm(&self, remaining: Duration) -> std::io::Result<()> {
        self.set_recv_timeout(Some(remaining))
    }

    fn make_nonblocking(&self) -> std::io::Result<()> {
        self.set_nonblocking(true)
    }
}
