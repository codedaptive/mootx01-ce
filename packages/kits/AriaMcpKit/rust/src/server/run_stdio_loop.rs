use std::io::{Read, Write};

use super::{dispatcher_from_config, ServerConfig};

/// Reads bytes from `reader`, splits on newline, parses each line as JSON,
/// dispatches, and writes responses to `writer` one line each. Malformed
/// lines emit a parseError response with a null id, so a client can recover
/// by sending the next well-formed request without restarting the server.
///
/// Frame size cap: if a partial line accumulates more than
/// `MAX_FRAME_BYTES` without a newline the loop exits cleanly. The peer
/// is expected to reconnect; the process does not crash or grow without bound.
///
/// Builds its dispatcher from `config` and serves it with
/// `runtime::serve_stdio`, the loop the runtime runs on the dispatcher it
/// hands off.
pub fn run_stdio_loop<R: Read, W: Write>(reader: R, writer: &mut W, config: ServerConfig) {
    // stdio mode: no stats store → monitoring_control = None.
    // moot_monitoring_status will report "unavailable" in this transport.
    crate::runtime::serve_stdio(reader, writer, &dispatcher_from_config(config, None));
}
