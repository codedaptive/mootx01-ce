use std::io::{self, Read};

use super::deadline_stream::DeadlineStream;
use super::remaining_timeout::remaining_timeout;

impl Read for DeadlineStream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.stream
            .set_read_timeout(Some(remaining_timeout(self.deadline)?))?;
        self.stream.read(buf)
    }
}
