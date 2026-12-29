// codechi:test zut
use super::powershell_output;

#[test]
fn powershell_output_cases() {
    let cases: [(&str, &[u8], &str); 4] = [
        ("ascii line with crlf", b"Ready\r\n", "Ready"),
        ("non-ascii path", b"C:\\Users\\Zo\xC3\xAB\\.mootx01\r\n", "C:\\Users\\Zo\u{eb}\\.mootx01"),
        ("bom prefixed", b"\xEF\xBB\xBFRunning\r\n", "Running"),
        ("empty", b"", ""),
    ];
    for (name, bytes, expected) in cases {
        assert_eq!(powershell_output(bytes), expected, "{name}");
    }
}
