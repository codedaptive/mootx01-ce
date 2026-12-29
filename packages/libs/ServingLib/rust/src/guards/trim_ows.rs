use loopback_http::HTTPRequest;

pub fn trim_ows(s: &str) -> &str {
    s.trim_matches(&HTTPRequest::HEADER_OWS[..])
}
