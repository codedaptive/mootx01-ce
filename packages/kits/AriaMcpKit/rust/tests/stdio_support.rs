use std::io::Cursor;

use aria_mcp::server::{run_stdio_loop, ServerConfig};

/// Drive the server loop with `input_bytes` and collect the output.
pub(crate) fn run_with(input: &[u8]) -> Vec<u8> {
    let reader = Cursor::new(input.to_vec());
    let mut writer = Vec::<u8>::new();
    let cfg = ServerConfig::default_inmemory();
    run_stdio_loop(reader, &mut writer, cfg);
    writer
}

/// Parse the first JSON-RPC response from a newline-delimited output buffer.
pub(crate) fn parse_first(output: &[u8]) -> serde_json::Value {
    let line = output
        .split(|&b| b == b'\n')
        .find(|l| !l.is_empty())
        .expect("expected at least one response line");
    serde_json::from_slice(line).expect("response must be valid JSON")
}
