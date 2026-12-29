use std::collections::HashMap;

use loopback_http::HTTPRequest;

pub fn get_request(headers: &[(&str, &str)]) -> HTTPRequest {
    HTTPRequest::new(
        "GET".into(),
        "/api/graph".into(),
        String::new(),
        headers.iter().map(|(name, value)| (name.to_string(), value.to_string())).collect::<HashMap<_, _>>(),
        Vec::new(),
        0,
    )
}
