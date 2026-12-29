use std::io::Write;

use loopback_http::HTTPResponse;

pub(super) fn write_serving_response(stream: &mut impl Write, response: &HTTPResponse) {
    let mut head = format!("HTTP/1.1 {} {}\r\n", response.status, HTTPResponse::reason(response.status));
    let mut headers: Vec<(&String, &String)> = response.headers.iter().collect();
    headers.sort_by_key(|(name, _)| (name.as_str() != "Content-Type", name.as_str()));
    for (name, value) in headers {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    head.push_str(&format!("Content-Length: {}\r\nConnection: close\r\n\r\n", response.body.len()));
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(&response.body);
}
