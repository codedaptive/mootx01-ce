use std::io::BufRead;

use super::MAX_FRAME_BYTES;

/// Read one newline-terminated line from `reader`, accumulating partial
/// chunks, and return it. Returns `None` on EOF or read error; returns
/// `Some(String)` when a complete line is found.
///
/// Unlike `BufReader::read_line`, this function enforces `MAX_FRAME_BYTES`:
/// if the accumulated length exceeds the cap before a newline is found the
/// function logs the overflow and returns `None` to close the loop — the
/// caller must not continue reading from a runaway peer.
///
/// Implementation uses `BufReader::fill_buf` + `consume` to inspect the
/// internal buffer in place without a byte-at-a-time read, giving the same
/// throughput as `read_line` while adding the size gate.
pub(crate) fn read_line_capped<R: BufRead>(reader: &mut R) -> Option<String> {
    let mut line = String::new();
    loop {
        // fill_buf() returns the bytes currently available in the internal
        // buffer without consuming them. On EOF it returns Ok(&[]).
        let available = match reader.fill_buf() {
            Ok(b) => b,
            Err(e) => {
                eprintln!("aria-mcp: read error: {e}");
                return None;
            }
        };
        if available.is_empty() {
            // EOF — return what we have, or None if the line is empty.
            if line.is_empty() {
                return None;
            }
            return Some(line);
        }
        let newline_pos = available.iter().position(|&b| b == b'\n');
        let consume_len = match newline_pos {
            Some(pos) => pos + 1, // consume through the newline
            None => available.len(), // consume all available bytes
        };
        // Accumulate into the line string. `from_utf8_lossy` replaces any invalid
        // UTF-8 sequences with the replacement character so the buffer never
        // contains unvalidated bytes. Legitimate MCP frames are always valid UTF-8
        // (JSON over stdio); the lossy path is a safety net only.
        let chunk = String::from_utf8_lossy(&available[..consume_len]);
        line.push_str(&chunk);
        reader.consume(consume_len);

        if line.len() > MAX_FRAME_BYTES {
            eprintln!(
                "aria-mcp stdio: frame size cap exceeded ({} > {}), closing input",
                line.len(),
                MAX_FRAME_BYTES
            );
            return None;
        }

        if newline_pos.is_some() {
            return Some(line);
        }
    }
}
