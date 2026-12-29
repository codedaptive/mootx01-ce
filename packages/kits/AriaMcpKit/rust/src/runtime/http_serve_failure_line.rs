/// Build the user-visible error line for a serve loop failure.
///
/// This message is emitted when `run_http_dispatcher` returns `Err`. At that
/// point the listener is already bound; the error comes from `local_addr()`
/// failing on the handed-in socket, from the accept thread failing to spawn,
/// or from that thread panicking (the only ways `spawn_http_dispatcher` and
/// its join return `Err`, through `run_http_dispatcher` or `run_http_loop`
/// alike). Naming a bind failure here would be false: the bind already
/// succeeded.
pub(super) fn http_serve_failure_line(banner: &str, port: u16, error: &std::io::Error) -> String {
    format!("{banner}: HTTP transport on 127.0.0.1:{port} failed while serving: {error}")
}
