// codechi:test zut
use super::port_file_text;

#[test]
fn digits_then_newline() {
    assert_eq!(port_file_text(53127), "53127\n");
    assert_eq!(port_file_text(1), "1\n");
    assert_eq!(port_file_text(65535), "65535\n");
}
