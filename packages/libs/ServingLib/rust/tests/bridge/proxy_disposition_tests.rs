// codechi:test zit
use serving_lib::{proxy_disposition, ProxyDisposition};

const BOOM: &[u8] = b"boom";
const ERROR_BODY: &[u8] = br#"{"jsonrpc":"2.0","id":7,"error":{"code":-32700,"message":"Parse error"}}"#;
const RESULT_BODY: &[u8] = br#"{"jsonrpc":"2.0","id":7,"result":{}}"#;

fn error(message: &str) -> ProxyDisposition {
    ProxyDisposition::Error(message.to_string())
}

#[test]
fn proxy_disposition_decision_table() {
    let rows: [(&str, Option<u16>, &[u8], bool, ProxyDisposition); 22] = [
        ("request 202 empty body is error", Some(202), b"", true, error("proxy: empty response (HTTP 202)")),
        ("request 202 body is relay", Some(202), BOOM, true, ProxyDisposition::Relay),
        ("notification 202 empty is silent", Some(202), b"", false, ProxyDisposition::Silent),
        ("notification 202 body is silent", Some(202), BOOM, false, ProxyDisposition::Silent),
        ("status200NonEmptyIsRelay", Some(200), BOOM, true, ProxyDisposition::Relay),
        ("status201NonEmptyIsRelay", Some(201), BOOM, true, ProxyDisposition::Relay),
        ("status200EmptyBodyIsError", Some(200), b"", true, error("proxy: empty response (HTTP 200)")),
        ("status500EmptyBodyIsError", Some(500), b"", true, error("proxy: empty response (HTTP 500)")),
        ("status503EmptyBodyIsError", Some(503), b"", true, error("proxy: empty response (HTTP 503)")),
        ("status 0 empty body is error", Some(0), b"", true, error("proxy: empty response (HTTP 0)")),
        ("status500NonEmptyBodyIsError", Some(500), BOOM, true, error("proxy: HTTP 500")),
        ("status503NonEmptyBodyIsError", Some(503), BOOM, true, error("proxy: HTTP 503")),
        ("status404NonEmptyBodyIsError", Some(404), BOOM, true, error("proxy: HTTP 404")),
        ("status 0 non-empty body is error", Some(0), BOOM, true, error("proxy: HTTP 0")),
        ("status 300 non-empty body is error", Some(300), BOOM, true, error("proxy: HTTP 300")),
        ("nilStatusCodeIsError", None, BOOM, true, error("proxy: non-HTTP response")),
        ("nilStatusCodeEmptyBodyIsError", None, b"", true, error("proxy: non-HTTP response")),
        ("status 500 JSON-RPC error body is relay", Some(500), ERROR_BODY, true, ProxyDisposition::Relay),
        ("status 400 JSON-RPC result body is relay", Some(400), RESULT_BODY, true, ProxyDisposition::Relay),
        ("status 500 id-only object is error", Some(500), br#"{"id":7}"#, true, error("proxy: HTTP 500")),
        ("notification 500 JSON-RPC error body is error", Some(500), ERROR_BODY, false, error("proxy: HTTP 500")),
        ("status 0 JSON-RPC error body is error", Some(0), ERROR_BODY, true, error("proxy: HTTP 0")),
    ];
    for (name, status, body, is_request, expected) in rows {
        assert_eq!(proxy_disposition(status, body, is_request), expected, "{name}");
    }
}
