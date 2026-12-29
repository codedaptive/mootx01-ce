// codechi:test zut
use super::*;

/// `find_header_end` finds the separator at the expected offset.
///
/// Byte layout of "HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}":
///   0–16  "HTTP/1.1 200 OK\r\n"  (17 bytes)
///  17–35  "Content-Length: 2\r\n" (19 bytes)
///  36–37  "\r\n"                  (blank line, 2 bytes)
///  38–39  "{}"
/// The \r\n\r\n window starts at position 34.
#[test]
fn find_header_end_found() {
    let buf = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}";
    let pos = find_header_end(buf);
    assert_eq!(pos, Some(34));
    // Body starts immediately after the 4-byte separator.
    assert_eq!(&buf[pos.unwrap() + 4..], b"{}");
}

/// `find_header_end` returns None when no separator is present.
#[test]
fn find_header_end_not_found() {
    let buf = b"no separator here";
    assert!(find_header_end(buf).is_none());
}
