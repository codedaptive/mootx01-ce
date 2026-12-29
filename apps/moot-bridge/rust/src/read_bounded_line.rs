use crate::BoundedLine;
use std::io::{self, BufRead};

/// Reads bytes before one LF, counting CR and an unterminated EOF tail as content.
/// Once over the cap, consumes without retaining any more bytes through LF or EOF.
/// UTF-8 is checked only after the size check: oversized invalid content is `OverCap`,
/// while within-cap invalid content is `NotUtf8`. Both consume through LF or EOF.
/// Retained content and requested capacity are capped at `max_bytes`; the allocator
/// may provide more capacity, which `clear` keeps until this read returns.
pub(crate) fn read_bounded_line<R: BufRead>(reader: &mut R, max_bytes: usize) -> io::Result<BoundedLine> {
    let mut line = Vec::new();
    let mut over_cap = false;
    let terminated = loop {
        let chunk = match reader.fill_buf() {
            Ok(chunk) => chunk,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        if chunk.is_empty() {
            break false;
        }
        let newline = chunk.iter().position(|byte| *byte == b'\n');
        let content_bytes = newline.unwrap_or(chunk.len());
        if !over_cap {
            if content_bytes > max_bytes - line.len() {
                over_cap = true;
                line.clear();
            } else {
                let required = line.len() + content_bytes;
                if required > line.capacity() {
                    // Grow geometrically for long in-bound lines, but cap the allocation
                    // explicitly: Vec's automatic growth can allocate beyond the byte cap.
                    let capacity = required.max(line.capacity().saturating_mul(2)).min(max_bytes);
                    line.reserve_exact(capacity - line.len());
                }
                line.extend_from_slice(&chunk[..content_bytes]);
            }
        }
        reader.consume(content_bytes + usize::from(newline.is_some()));
        if newline.is_some() {
            break true;
        }
    };
    if over_cap {
        Ok(BoundedLine::OverCap { terminated })
    } else if line.is_empty() && !terminated {
        Ok(BoundedLine::Eof)
    } else {
        Ok(match String::from_utf8(line) {
            Ok(line) => BoundedLine::Line(line),
            Err(_) => BoundedLine::NotUtf8,
        })
    }
}

#[cfg(test)]
mod read_bounded_line_tests;
