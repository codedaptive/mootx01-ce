// codechi:test zut
use super::read_lane_request;
use std::io::Cursor;

#[test]
fn reads_only_content_length_bytes() {
    let input = b"POST /mcp HTTP/1.1\r\nContent-Length: 3\r\n\r\nabcEXTRA";
    let request = read_lane_request(&mut Cursor::new(input)).unwrap();
    assert_eq!(request.method, "POST");
    assert_eq!(request.path, "/mcp");
    assert_eq!(request.body, b"abc");
    assert!(!request.truncated);
}

#[test]
fn body_over_one_mib_is_capped_and_truncated() {
    let mut input = b"POST /mcp HTTP/1.1\r\nContent-Length: 1048577\r\n\r\n".to_vec();
    let body: Vec<u8> = (0..1_048_577).map(|i| (i % 251) as u8).collect();
    input.extend_from_slice(&body);
    let request = read_lane_request(&mut Cursor::new(input)).unwrap();
    assert_eq!(request.body, body[..1_048_576]);
    assert!(request.truncated);
}

#[test]
fn one_mib_body_is_not_truncated() {
    let mut input = b"POST /mcp HTTP/1.1\r\nContent-Length: 1048576\r\n\r\n".to_vec();
    let body: Vec<u8> = (0..1_048_576).map(|i| (i % 251) as u8).collect();
    input.extend_from_slice(&body);
    let request = read_lane_request(&mut Cursor::new(input)).unwrap();
    assert_eq!(request.body, body);
    assert!(!request.truncated);
}

#[test]
fn short_body_is_truncated() {
    let request = read_lane_request(&mut Cursor::new(b"POST /mcp HTTP/1.1\r\nContent-Length: 10\r\n\r\nabc")).unwrap();
    assert_eq!(request.body, b"abc");
    assert!(request.truncated);
}

#[test]
fn header_names_are_case_insensitive() {
    let request = read_lane_request(&mut Cursor::new(b"POST /mcp HTTP/1.1\r\ncOnTeNt-LeNgTh: 2\r\nhOsT: LOCALHOST:80\r\noRiGiN: https://example.test\r\naUtHoRiZaTiOn: Bearer abc123\r\n\r\n{}" )).unwrap();
    assert_eq!(request.body, b"{}");
    assert_eq!(request.headers.get("host").map(String::as_str), Some("LOCALHOST:80"));
    assert_eq!(request.headers.get("origin").map(String::as_str), Some("https://example.test"));
    assert_eq!(request.headers.get("authorization").map(String::as_str), Some("Bearer abc123"));
    assert!(!request.truncated);
}

#[test]
fn header_values_trim_only_http_optional_whitespace() {
    let request = read_lane_request(&mut Cursor::new("GET / HTTP/1.1\r\nHost: \u{a0}localhost\r\n\r\n".as_bytes())).unwrap();
    assert_eq!(request.headers.get("host").map(String::as_str), Some("\u{a0}localhost"));
    let request = read_lane_request(&mut Cursor::new(b"GET / HTTP/1.1\r\nHost: \tlocalhost\t \r\n\r\n")).unwrap();
    assert_eq!(request.headers.get("host").map(String::as_str), Some("localhost"));
}

#[test]
fn malformed_head_is_refused() {
    let cases = [
        ("bare LF in header", "GET / HTTP/1.1\r\nX-A: v\nAuthorization: Bearer x\r\n\r\n"),
        ("bare CR in header", "GET / HTTP/1.1\r\nX-A: v\rHost: localhost\r\n\r\n"),
        ("bare LF in request line", "GET / HTTP/1.1\nHost: localhost\r\n\r\n"),
        ("non-tchar KELVIN SIGN name", "GET / HTTP/1.1\r\nX-\u{212A}ey: v\r\n\r\n"),
        ("at sign in name", "GET / HTTP/1.1\r\nX@Y: v\r\n\r\n"),
        ("inner SP in name", "GET / HTTP/1.1\r\nX Y: v\r\n\r\n"),
        ("SP before colon", "GET / HTTP/1.1\r\nHost : localhost\r\n\r\n"),
        ("empty name", "GET / HTTP/1.1\r\n: v\r\n\r\n"),
        ("obs-fold", "GET / HTTP/1.1\r\nX-A: v\r\n folded\r\n\r\n"),
        ("malformed request", "malformed\r\n\r\n"),
    ];
    let mut failures = Vec::new();
    for (label, input) in cases {
        if std::panic::catch_unwind(|| {
            assert!(read_lane_request(&mut Cursor::new(input.as_bytes())).is_none(), "{label}");
        }).is_err() {
            failures.push(label);
        }
    }
    assert!(failures.is_empty(), "refused head cases accepted: {failures:?}");
}

#[test]
fn invalid_or_differing_content_length_is_refused() {
    let cases = [
        ("negative", "Content-Length: -5"),
        ("positive sign", "Content-Length: +5"),
        ("letters", "Content-Length: abc"),
        ("empty", "Content-Length:"),
        ("inner space", "Content-Length: 1 2"),
        ("non-breaking space", "Content-Length: \u{a0}5"),
        ("ideographic space", "Content-Length: 5\u{3000}"),
        ("Arabic-Indic digit", "Content-Length: \u{0665}"),
        ("overflow", "Content-Length: 9223372036854775808"),
        ("differing repeats", "Content-Length: 5\r\nContent-Length: 6"),
        ("differing mixed-case repeats", "Content-Length: 5\r\ncontent-length: 6"),
        ("invalid repeat", "Content-Length: 5\r\nContent-Length: abc"),
    ];
    let mut failures = Vec::new();
    for (label, headers) in cases {
        let input = format!("POST /mcp HTTP/1.1\r\n{headers}\r\n\r\nabcdef");
        if std::panic::catch_unwind(|| {
            assert!(read_lane_request(&mut Cursor::new(input.as_bytes())).is_none(), "{label}");
        }).is_err() {
            failures.push(label);
        }
    }
    assert!(failures.is_empty(), "invalid Content-Length cases accepted: {failures:?}");
}

#[test]
fn valid_content_length_forms_are_read() {
    let cases: [(&str, &str, &str, &[u8], bool); 4] = [
        ("equal repeats", "Content-Length: 005\r\nContent-Length: 5", "abcdef", b"abcde", false),
        ("optional whitespace", "Content-Length: \t3\t ", "abcdef", b"abc", false),
        ("zero", "Content-Length: 0", "abcdef", b"", false),
        ("maximum and short body", "Content-Length: 9223372036854775807", "abc", b"abc", true),
    ];
    let mut failures = Vec::new();
    for (label, headers, body, expected, truncated) in cases {
        let input = format!("POST /mcp HTTP/1.1\r\n{headers}\r\n\r\n{body}");
        if std::panic::catch_unwind(|| {
            let request = read_lane_request(&mut Cursor::new(input.as_bytes())).unwrap();
            assert_eq!(request.body, expected, "{label}");
            assert_eq!(request.truncated, truncated, "{label}");
        }).is_err() {
            failures.push(label);
        }
    }
    assert!(failures.is_empty(), "valid Content-Length cases failed: {failures:?}");
}
