// codechi:test zit
use super::super::test_support::{NEW_EXE, OLD_EXE};
use super::repointed_hermes_text;

const OURS_OLD: &str = r#"model: hermes-4
mcp_servers:
  other:
    command: C:\Users\bob\AppData\Local\Programs\mootx01\mootx01.exe
  mootx01:
    command: C:\Users\bob\AppData\Local\Programs\mootx01\mootx01.exe
    args: ["serve"]
    env:
      MOOTX01_HTTP_PORT: ""
display: compact
"#;

const OURS_NEW: &str = r#"model: hermes-4
mcp_servers:
  other:
    command: C:\Users\bob\AppData\Local\Programs\mootx01\mootx01.exe
  mootx01:
    command: C:\Users\bob\.mootx01\bin\mootx01.exe
    args: ["serve"]
    env:
      MOOTX01_HTTP_PORT: ""
display: compact
"#;

const FOREIGN_ONLY: &str = r#"mcp_servers:
  mootx01:
    url: http://127.0.0.1:7777/mcp
  other:
    command: C:\Users\bob\AppData\Local\Programs\mootx01\mootx01.exe
"#;

const ANOTHER_EXE: &str = r#"mcp_servers:
  mootx01:
    command: C:\tools\mootx01.exe
    args: ["serve"]
"#;

#[test]
fn repointed_hermes_text_cases() {
    let cases = [
        ("our entry names the old exe", OURS_OLD, Some(OURS_NEW)),
        ("only a foreign entry names it", FOREIGN_ONLY, None),
        ("our entry names another exe", ANOTHER_EXE, None),
    ];
    for (name, text, expected) in cases {
        assert_eq!(repointed_hermes_text(text, "mootx01", OLD_EXE, NEW_EXE).as_deref(), expected, "{name}");
    }
}
