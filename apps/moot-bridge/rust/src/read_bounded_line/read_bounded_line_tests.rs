// codechi:test zit
use super::*;

#[test]
fn non_utf8_line_is_refused_and_the_next_line_still_reads() {
    let mut reader = &b"\xff\xfe\n{\"jsonrpc\":\"2.0\",\"id\":42,\"method\":\"initialize\"}\n"[..];
    let first = read_bounded_line(&mut reader, 64);
    assert!(first.is_ok());
    assert!(!matches!(
        first,
        Ok(BoundedLine::Line(_) | BoundedLine::Eof | BoundedLine::OverCap { .. })
    ));
    assert!(matches!(
        read_bounded_line(&mut reader, 64),
        Ok(BoundedLine::Line(s)) if s == r#"{"jsonrpc":"2.0","id":42,"method":"initialize"}"#
    ));
}
