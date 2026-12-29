/// Maximum `rpc` frame accepted from stdin, in bytes.
///
/// 4 MiB, matching the daemon's `max_body_bytes` default
/// (`aria_mcp` `runtime::parse_max_body_bytes`). A frame larger than this is refused by the
/// receiving end regardless, so buffering more than the daemon will ever
/// read is pure waste. The largest legitimate botLink payload is a single
/// `tools/call` frame, orders of magnitude below the cap.
pub(super) const MAX_STDIN_FRAME_BYTES: usize = 4 * 1024 * 1024;
