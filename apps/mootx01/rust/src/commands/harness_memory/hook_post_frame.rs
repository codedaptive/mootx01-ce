use super::*;

/// Short-timeout HTTP POST for the hook path.
///
/// connect_timeout = HOOK_CONNECT_TIMEOUT_SECS, read_timeout = HOOK_READ_TIMEOUT_SECS.
/// On timeout, returns `Err` — the caller's existing allow-through fallback handles it.
/// The response parsing mirrors `daemon_client::post_frame` exactly.
pub(super) fn hook_post_frame(port: u16, frame: &[u8]) -> io::Result<(u16, Vec<u8>)> {
    use std::net::TcpStream;
    use std::time::Duration;

    let mut stream = TcpStream::connect_timeout(
        &std::net::SocketAddr::from(([127, 0, 0, 1], port)),
        Duration::from_secs(HOOK_CONNECT_TIMEOUT_SECS),
    )?;
    stream.set_read_timeout(Some(Duration::from_secs(HOOK_READ_TIMEOUT_SECS)))?;

    let mut request = format!(
        "POST / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        frame.len()
    )
    .into_bytes();
    request.extend_from_slice(frame);
    stream.write_all(&request)?;
    stream.flush()?;

    let mut raw = Vec::new();
    stream.read_to_end(&mut raw)?;

    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .map(|i| i + 4)
        .unwrap_or(raw.len());
    let head = String::from_utf8_lossy(&raw[..split.min(raw.len())]);
    let status: u16 = head
        .lines()
        .next()
        .and_then(|l| l.split(' ').nth(1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let mut body = raw[split.min(raw.len())..].to_vec();
    if let Some(len) = head
        .lines()
        .find(|l| l.to_ascii_lowercase().starts_with("content-length:"))
        .and_then(|l| l.split(':').nth(1))
        .and_then(|v| v.trim().parse::<usize>().ok())
    {
        body.truncate(len);
    }
    Ok((status, body))
}
