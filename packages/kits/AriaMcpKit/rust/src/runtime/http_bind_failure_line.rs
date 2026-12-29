/// Build the user-visible error line for a TCP bind failure.
///
/// This message is emitted when `bind_loopback(port)` itself returns `Err`.
/// The listener does not exist yet, so the failure is specifically that the
/// address could not be claimed — distinct from a serve failure that happens
/// after the socket is already bound.
pub(super) fn http_bind_failure_line(banner: &str, port: u16, error: &std::io::Error) -> String {
    format!("{banner}: cannot bind HTTP transport on 127.0.0.1:{port}: {error}")
}
