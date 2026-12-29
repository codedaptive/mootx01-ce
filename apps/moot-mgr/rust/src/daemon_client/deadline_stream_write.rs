use std::io::{self, Write};

use super::deadline_stream::DeadlineStream;
use super::remaining_timeout::remaining_timeout;

impl Write for DeadlineStream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.stream
            .set_write_timeout(Some(remaining_timeout(self.deadline)?))?;
        self.stream.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stream
            .set_write_timeout(Some(remaining_timeout(self.deadline)?))?;
        self.stream.flush()
    }
}
