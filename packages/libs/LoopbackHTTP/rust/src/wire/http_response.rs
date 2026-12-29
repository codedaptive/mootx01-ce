use std::collections::HashMap;

#[allow(clippy::upper_case_acronyms)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HTTPResponse {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
}

impl HTTPResponse {
    pub fn new(status: u16, headers: HashMap<String, String>, body: Vec<u8>) -> HTTPResponse {
        HTTPResponse { status, headers, body }
    }

    pub fn json(status: u16, body: Vec<u8>) -> HTTPResponse {
        HTTPResponse::new(status, HashMap::from([("Content-Type".into(), "application/json".into())]), body)
    }

    pub fn asset(content_type: &str, body: Vec<u8>) -> HTTPResponse {
        HTTPResponse::new(
            200,
            HashMap::from([
                ("Content-Type".into(), content_type.into()),
                ("Cache-Control".into(), "no-store".into()),
            ]),
            body,
        )
    }

    pub fn not_found() -> HTTPResponse {
        HTTPResponse::json(404, br#"{"error":"not_found"}"#.to_vec())
    }
}
