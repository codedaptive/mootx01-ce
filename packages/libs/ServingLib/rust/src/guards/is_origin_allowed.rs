use super::trim_ows;

pub fn is_origin_allowed(origin: Option<&str>) -> bool {
    match origin.map(trim_ows) {
        None | Some("") => true,
        Some(o) => is_loopback_origin(o),
    }
}

fn is_loopback_origin(origin: &str) -> bool {
    let lo = origin.to_ascii_lowercase();
    [
        "http://127.0.0.1",
        "http://localhost",
        "https://127.0.0.1",
        "https://localhost",
        "http://[::1]",
        "https://[::1]",
    ]
    .iter()
    .any(|prefix| lo.strip_prefix(prefix).is_some_and(is_valid_origin_suffix))
}

fn is_valid_origin_suffix(suffix: &str) -> bool {
    suffix.is_empty()
        || suffix.strip_prefix(':').is_some_and(|port| !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()))
}
