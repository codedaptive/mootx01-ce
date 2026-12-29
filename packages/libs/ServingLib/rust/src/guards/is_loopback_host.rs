use super::trim_ows;

pub fn is_loopback_host(host: Option<&str>) -> bool {
    let Some(raw) = host else { return true };
    let value = trim_ows(raw);
    if value.is_empty() {
        return true;
    }
    let host_end = if value.starts_with('[') {
        match value.find(']') {
            Some(close) => close + 1,
            None => return false,
        }
    } else {
        value.find(':').unwrap_or(value.len())
    };
    let (name, rest) = value.split_at(host_end);
    let name_ok =
        name == "[::1]" || name.eq_ignore_ascii_case("127.0.0.1") || name.eq_ignore_ascii_case("localhost");
    let port_ok = match rest.strip_prefix(':') {
        None => rest.is_empty(),
        Some(port) => {
            (1..=5).contains(&port.len())
                && port.bytes().all(|b| b.is_ascii_digit())
                && port.parse::<u32>().is_ok_and(|n| (1..=65535).contains(&n))
        }
    };
    name_ok && port_ok
}
