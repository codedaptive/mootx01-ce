pub fn redact_postgres_url(url: &str) -> String {
    let Some(after_scheme) = url.strip_prefix("postgres://").or_else(|| url.strip_prefix("postgresql://")) else {
        return "configured".to_owned();
    };
    if after_scheme.matches('@').nth(1).is_some() {
        return "configured".to_owned();
    }
    let authority = after_scheme.split(['/', '?']).next().unwrap_or("");
    let host_port = authority.rsplit('@').next().unwrap_or(authority);
    let host = host_port.split(':').next().unwrap_or(host_port);
    if host.is_empty() {
        "configured".to_owned()
    } else {
        host.to_owned()
    }
}
