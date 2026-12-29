// codechi:test zit
use super::super::test_support::{NEW_EXE, OLD_EXE};
use super::repointed_continue_text;

const OURS_OLD: &str = "command: C:\\Users\\bob\\AppData\\Local\\Programs\\mootx01\\mootx01.exe\r\nargs: [\"serve\"]\r\nenv:\r\n  MOOTX01_HTTP_PORT: \"\"\r\n";
const OURS_NEW: &str = "command: C:\\Users\\bob\\.mootx01\\bin\\mootx01.exe\r\nargs: [\"serve\"]\r\nenv:\r\n  MOOTX01_HTTP_PORT: \"\"\r\n";

#[test]
fn repointed_continue_text_cases() {
    let cases = [
        ("names the old exe", OURS_OLD, Some(OURS_NEW)),
        ("names another exe", "command: C:\\tools\\mootx01.exe\nargs: []\n", None),
        ("http entry", "type: streamable-http\nurl: http://127.0.0.1:7777/mcp\n", None),
    ];
    for (name, text, expected) in cases {
        assert_eq!(repointed_continue_text(text, OLD_EXE, NEW_EXE).as_deref(), expected, "{name}");
    }
}
