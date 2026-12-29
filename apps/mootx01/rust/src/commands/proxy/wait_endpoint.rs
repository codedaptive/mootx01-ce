pub(super) fn wait_endpoint(daemon_url: Option<String>, port: u16) -> String {
    daemon_url.unwrap_or_else(|| format!("http://127.0.0.1:{port}"))
}
