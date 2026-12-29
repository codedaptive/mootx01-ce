// codechi:test zut
use super::{parse_port, setup_code};

#[test]
fn port_with_or_without_newline() {
    assert_eq!(parse_port(b"4242\n"), Some(4242));
    assert_eq!(parse_port(b"4242"), Some(4242));
    assert_eq!(parse_port(b"65535\n"), Some(65_535));
    assert_eq!(parse_port(b"1\n"), Some(1));
}

#[test]
fn port_out_of_range_or_not_digits_is_refused() {
    for text in [&b"0\n"[..], b"65536\n", b"", b"\n", b"+4242\n", b" 4242\n", b"4242\n\n", b"4242\r\n", b"000001\n"] {
        assert_eq!(parse_port(text), None, "{text:?}");
    }
}

#[test]
fn code_of_letters_and_digits_is_taken() {
    assert_eq!(setup_code(br#"{"code":"ABCD234567"}"#).as_deref(), Some("ABCD234567"));
}

#[test]
fn code_that_could_carry_terminal_control_bytes_is_refused() {
    for reply in [
        &br#"{"code":"\u001b[2J"}"#[..],
        br#"{"code":"ABC\nDEF"}"#,
        br#"{"code":"ABC DEF"}"#,
        br#"{"code":""}"#,
        br#"{"code":"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"}"#,
        br#"{"code":7}"#,
        br#"{}"#,
        b"not json",
    ] {
        assert_eq!(setup_code(reply), None);
    }
}
