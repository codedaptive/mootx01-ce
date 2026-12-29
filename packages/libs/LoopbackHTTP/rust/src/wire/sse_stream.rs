use crate::POSIXSocket;
use std::os::unix::io::RawFd;

const RESPONSE_HEAD: &[u8] =
    b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: keep-alive\r\n\r\n";

#[allow(clippy::upper_case_acronyms)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SSEStream {
    pub fd: RawFd,
}

impl SSEStream {
    pub fn new(fd: RawFd) -> SSEStream {
        SSEStream { fd }
    }

    pub fn write_head(&self) -> bool {
        POSIXSocket::send_all(self.fd, RESPONSE_HEAD)
    }

    pub fn send(&self, payload: &str) -> bool {
        POSIXSocket::send_all(self.fd, &frame(payload, b"data: "))
    }

    pub fn send_comment(&self, text: &str) -> bool {
        POSIXSocket::send_all(self.fd, &frame(text, b": "))
    }
}

fn frame(text: &str, prefix: &[u8]) -> Vec<u8> {
    let bytes = text.as_bytes();
    let mut block = Vec::with_capacity(bytes.len() + prefix.len() + 2);
    let mut start = 0;
    let mut i = 0;
    while i < bytes.len() {
        let byte = bytes[i];
        if byte != b'\n' && byte != b'\r' {
            i += 1;
            continue;
        }
        push_line(&mut block, prefix, &bytes[start..i]);
        if byte == b'\r' && bytes.get(i + 1) == Some(&b'\n') {
            i += 1;
        }
        i += 1;
        start = i;
    }
    push_line(&mut block, prefix, &bytes[start..]);
    block.push(b'\n');
    block
}

fn push_line(block: &mut Vec<u8>, prefix: &[u8], segment: &[u8]) {
    block.extend_from_slice(prefix);
    block.extend_from_slice(segment);
    block.push(b'\n');
}
