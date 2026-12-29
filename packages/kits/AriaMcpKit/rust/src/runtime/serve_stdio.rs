//! `serve_stdio`: the stdio lane over a dispatcher already built.

use std::io::{BufReader, Read, Write};

use crate::dispatcher::Dispatcher;
use crate::server::{handle_frame, read_line_capped};

/// Serve newline-delimited JSON-RPC frames from `reader` to `writer` with
/// `dispatcher` until EOF, a read error or the frame size cap
/// (`crate::server::run_stdio_loop` describes the framing). Blank lines are
/// skipped.
pub(crate) fn serve_stdio<R: Read, W: Write>(reader: R, writer: &mut W, dispatcher: &Dispatcher) {
    let mut buf = BufReader::new(reader);
    while let Some(line) = read_line_capped(&mut buf) {
        let trimmed = line.trim_end_matches('\n').trim_end_matches('\r');
        if !trimmed.is_empty() {
            handle_frame(trimmed.as_bytes(), writer, dispatcher);
        }
    }
}
