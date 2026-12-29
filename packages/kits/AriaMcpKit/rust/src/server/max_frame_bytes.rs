/// Maximum frame size for the stdio read loop.
/// Public so integration tests can verify the cap triggers at the correct boundary.
///
/// A peer writing bytes without a newline terminator would cause the
/// `BufReader::read_line` accumulation buffer to grow without bound,
/// eventually exhausting process memory (local DoS). This cap limits the
/// accumulated line length: once a partial line exceeds `MAX_FRAME_BYTES`
/// with no newline the loop exits cleanly rather than growing further.
/// 4 MiB matches the default request body cap of the HTTP transport
/// (`MOOTX01_HTTP_MAX_BODY_BYTES`): large enough for any legitimate MCP payload
/// and small enough to bound per-connection memory to a known ceiling.
pub const MAX_FRAME_BYTES: usize = 4 * 1024 * 1024;
