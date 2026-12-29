// codechi:test zit
use loopback_http::HTTPHeadRefusal::{BareCR, BareLF};
use loopback_http::{HTTPHeadRefusal, HTTPRequest};

const PH1: &[u8] = b"GET /p?a=1?b=2 HTTP/1.1\r\nX-Thing:   first  \r\nx-THING: \tlast value\t \r\nContent-Length: 005\r\nContent-Length: 5\r\n\r\n";
const NOCOLON: &[u8] = b"GET / HTTP/1.1\r\nnocolon\r\nA: b\r\n\r\n";
const COMBINING: &str = "GET / HTTP/1.1\r\nHost:\u{0301}x\r\n\r\n";
const DOUBLE_SP: &[u8] = b"GET  /x  HTTP/1.1\r\n\r\n";
const BANG_NOCOLON: &[u8] = b"!GET / HTTP/1.1\r\nnocolon\r\nA: b\r\n\r\n";
const BARE_LF_HEAD: &[u8] = b"GET / HTTP/1.1\nHost: x\r\n\r\n";
const BARE_CR_HEAD: &[u8] = b"GET / HTTP/1.1\r\nHo\rst: x\r\n\r\n";

#[test]
fn bare_line_break() {
    let rows: [(&str, &[u8], bool, Option<HTTPHeadRefusal>); 26] = [
        ("BL-1", b"GET / HTTP/1.1\r\nHost: x", true, None),
        ("BL-2", b"GET / HTTP/1.1\r\nHost: x\r", true, None),
        ("BL-3", b"GET / HTTP/1.1\r\nHost: x\r", false, Some(BareCR)),
        ("BL-4", b"GET / HTTP/1.1\nHost: x", true, Some(BareLF)),
        ("BL-5", b"GET / HTTP/1.1\rHost: x", true, Some(BareCR)),
        ("BL-6", b"\nHost: x", true, Some(BareLF)),
        ("BL-7", b"", true, None),
        ("BL-8", &[0xFF, 0x0D, 0x0A], true, None),
        ("BL-9", PH1, true, None),
        ("BL-10", PH1, false, None),
        ("BL-11", NOCOLON, true, None),
        ("BL-12", NOCOLON, false, None),
        ("BL-13", COMBINING.as_bytes(), true, None),
        ("BL-14", COMBINING.as_bytes(), false, None),
        ("BL-15", DOUBLE_SP, true, None),
        ("BL-16", DOUBLE_SP, false, None),
        ("BL-17", &BANG_NOCOLON[1..], true, None),
        ("BL-18", &BANG_NOCOLON[1..], false, None),
        ("BL-19", BARE_LF_HEAD, true, Some(BareLF)),
        ("BL-20", BARE_LF_HEAD, false, Some(BareLF)),
        ("BL-21", BARE_CR_HEAD, true, Some(BareCR)),
        ("BL-22", BARE_CR_HEAD, false, Some(BareCR)),
        ("BL-23", &b"!\nX"[1..], true, Some(BareLF)),
        ("BL-24", b"\nX\rY", true, Some(BareLF)),
        ("BL-25", b"\rX\nY", true, Some(BareCR)),
        ("BL-26", &[0xE2, 0x82], true, None),
    ];
    for (id, head, partial, expected) in rows {
        assert_eq!(HTTPRequest::bare_line_break(head, partial), expected, "{id}");
    }
}
