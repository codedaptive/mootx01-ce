use super::{JEV_HOST, JEV_PATH};

/// The request bytes: `POST /v1/systemone HTTP/1.0` with the host, the bearer
/// token, the JSON content type, the body's length and `Connection: close`.
pub fn jev_request_bytes(body: &[u8], bearer: &str) -> Vec<u8> {
    let mut request = format!(
        "POST {JEV_PATH} HTTP/1.0\r\nHost: {JEV_HOST}\r\nAuthorization: Bearer {bearer}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )
    .into_bytes();
    request.extend_from_slice(body);
    request
}
