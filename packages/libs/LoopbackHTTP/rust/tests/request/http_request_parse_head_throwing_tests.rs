// codechi:test zit
use std::collections::HashMap;

use loopback_http::{HTTPHeadRefusal, HTTPRequest};

#[test]
fn parse_head_throwing() {
    let rows: [(&str, &[u8], Option<HTTPHeadRefusal>); 11] = [
        ("PH-X1", b"GET / HTTP/1.1\r\nA: \xFF\r\n\r\n", Some(HTTPHeadRefusal::NotUTF8)),
        ("PH-X2", b"GET / HTTP/1.1\nHost: x\r\n\r\n", Some(HTTPHeadRefusal::BareLF)),
        ("PH-X3", b"GET / HTTP/1.1\r\nHo\rst: x\r\n\r\n", Some(HTTPHeadRefusal::BareCR)),
        ("PH-X4", b"GET\r\n\r\n", Some(HTTPHeadRefusal::ShortRequestLine)),
        ("PH-X5", b"GET / HTTP/1.1\r\nA: b\r\n c\r\n\r\n", Some(HTTPHeadRefusal::ObsFold)),
        ("PH-X6", b"GET / HTTP/1.1\r\nHo st: x\r\n\r\n", Some(HTTPHeadRefusal::InvalidFieldName)),
        (
            "PH-X7",
            b"POST / HTTP/1.1\r\nContent-Length: -1\r\n\r\n",
            Some(HTTPHeadRefusal::InvalidContentLength),
        ),
        (
            "PH-X8",
            b"POST / HTTP/1.1\r\nContent-Length: 5\r\nContent-Length: 6\r\n\r\n",
            Some(HTTPHeadRefusal::DifferingContentLength),
        ),
        ("PH-X9", b"GET / HTTP/1.1\r\nHost: x\r\n", Some(HTTPHeadRefusal::MissingTerminator)),
        ("PT-1", b"GET /p?a=1 HTTP/1.1\r\nHost: example\r\nContent-Length: 5\r\n\r\n", None),
        ("PT-2", b"GET / HTTP/1.1\nHo st: x\r\n\r\n", Some(HTTPHeadRefusal::BareLF)),
    ];
    for (id, head, refusal) in rows {
        let result = HTTPRequest::parse_head_throwing(head);
        if let Some(refusal) = refusal {
            assert_eq!(result.err(), Some(refusal), "{id}");
            continue;
        }
        let request = result.unwrap_or_else(|refusal| panic!("{id}: refused {refusal}"));
        let expected = HashMap::from([
            ("host".to_string(), "example".to_string()),
            ("content-length".to_string(), "5".to_string()),
        ]);
        assert_eq!(request.method, "GET", "{id}");
        assert_eq!(request.path, "/p", "{id}");
        assert_eq!(request.query, "a=1", "{id}");
        assert_eq!(request.headers, expected, "{id}");
        assert_eq!(request.content_length, 5, "{id}");
        assert!(request.body.is_empty(), "{id}");
    }
}
