use std::io::{ErrorKind, Read};

use super::{FrameRead, FrameSource, MAX_FRAME_BYTES};

const READ_CHUNK_BYTES: usize = 64 * 1024;

pub struct LineFrameSource<R: Read> {
    reader: R,
    pending: Vec<u8>,
    discarding: bool,
}

impl<R: Read> LineFrameSource<R> {
    pub fn new(reader: R) -> Self {
        LineFrameSource { reader, pending: Vec::new(), discarding: false }
    }

    fn take_line(&mut self) -> Option<Vec<u8>> {
        let newline = self.pending.iter().position(|byte| *byte == b'\n')?;
        let mut line: Vec<u8> = self.pending.drain(..=newline).collect();
        line.pop();
        strip_trailing_cr(&mut line);
        Some(line)
    }

    fn fill(&mut self) -> std::io::Result<usize> {
        let start = self.pending.len();
        let room = (MAX_FRAME_BYTES + 1 - start).min(READ_CHUNK_BYTES);
        self.pending.resize(start + room, 0);
        let read = loop {
            match self.reader.read(&mut self.pending[start..]) {
                Err(error) if error.kind() == ErrorKind::Interrupted => continue,
                other => break other,
            }
        };
        self.pending.truncate(start + *read.as_ref().unwrap_or(&0));
        read
    }
}

impl<R: Read> FrameSource for LineFrameSource<R> {
    fn next_frame(&mut self) -> std::io::Result<FrameRead> {
        loop {
            if let Some(line) = self.take_line() {
                if std::mem::take(&mut self.discarding) {
                    continue;
                }
                return Ok(FrameRead::Frame(line));
            }
            if self.pending.len() > MAX_FRAME_BYTES {
                self.pending.clear();
                if !std::mem::replace(&mut self.discarding, true) {
                    return Ok(FrameRead::Oversized);
                }
            }
            if self.fill()? == 0 {
                let mut tail = std::mem::take(&mut self.pending);
                if std::mem::take(&mut self.discarding) || tail.is_empty() {
                    return Ok(FrameRead::End);
                }
                strip_trailing_cr(&mut tail);
                return Ok(FrameRead::Frame(tail));
            }
        }
    }
}

fn strip_trailing_cr(line: &mut Vec<u8>) {
    while line.last() == Some(&b'\r') {
        line.pop();
    }
}
