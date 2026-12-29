// codechi:test rit
use std::path::Path;

use super::super::test_support::{client, tmp};
use super::repoint_client_entries;
use super::test_support::{NEW_EXE, OLD_EXE};

const CURSOR_OLD: &str = r#"{"mcpServers":{"mootx01":{"command":"C:\\Users\\bob\\AppData\\Local\\Programs\\mootx01\\mootx01.exe","args":["proxy"],"env":{}},"other":{"command":"C:\\Users\\bob\\AppData\\Local\\Programs\\mootx01\\mootx01.exe"}}}"#;
const CURSOR_NEW: &str = r#"{
  "mcpServers": {
    "mootx01": {
      "command": "C:\\Users\\bob\\.mootx01\\bin\\mootx01.exe",
      "args": [
        "proxy"
      ],
      "env": {}
    },
    "other": {
      "command": "C:\\Users\\bob\\AppData\\Local\\Programs\\mootx01\\mootx01.exe"
    }
  }
}
"#;
const GEMINI_OTHER: &str = r#"{"mcpServers":{"mootx01":{"command":"C:\\tools\\mootx01.exe"}}}"#;
const CODEX_BOM_OLD: &str = "\u{feff}model = \"o3\"\n[mcp_servers.mootx01]\ncommand = \"C:\\\\Users\\\\bob\\\\AppData\\\\Local\\\\Programs\\\\mootx01\\\\mootx01.exe\"\nargs = [\"serve\"]\n";
const CODEX_BOM_NEW: &str =
    "\u{feff}model = \"o3\"\n[mcp_servers.mootx01]\ncommand = \"C:\\\\Users\\\\bob\\\\.mootx01\\\\bin\\\\mootx01.exe\"\nargs = [\"serve\"]\n";
const HERMES_NOT_UTF8: &[u8] = b"mcp_servers:\n  mootx01:\n    command: C:\\tools\\\xff.exe\n";

#[test]
fn repoint_client_entries_cases() {
    let cases: [(&str, &str, Option<&[u8]>, Option<&str>, Option<&[u8]>, usize); 6] = [
        (
            "cursor json repointed, foreign entry untouched",
            "cursor",
            Some(CURSOR_OLD.as_bytes()),
            Some(r"  ✓ Cursor: MCP entry now runs C:\Users\bob\.mootx01\bin\mootx01.exe"),
            Some(CURSOR_NEW.as_bytes()),
            2,
        ),
        ("json naming another exe", "gemini-cli", Some(GEMINI_OTHER.as_bytes()), None, Some(GEMINI_OTHER.as_bytes()), 1),
        (
            "broken json",
            "claude-code",
            Some(b"{ not json"),
            Some("mootx01 upgrade: warning: Claude Code: parse {path}: key must be a string at line 1 column 3"),
            Some(b"{ not json"),
            1,
        ),
        (
            "codex toml with a bom",
            "codex",
            Some(CODEX_BOM_OLD.as_bytes()),
            Some(r"  ✓ Codex (Desktop & CLI): MCP entry now runs C:\Users\bob\.mootx01\bin\mootx01.exe"),
            Some(CODEX_BOM_NEW.as_bytes()),
            2,
        ),
        (
            "yaml not valid utf-8",
            "hermes",
            Some(HERMES_NOT_UTF8),
            Some("mootx01 upgrade: warning: Hermes: read {path}: not valid UTF-8"),
            Some(HERMES_NOT_UTF8),
            1,
        ),
        ("not a file", "kiro", None, None, None, 0),
    ];
    for (name, id, initial, expected_line, expected_bytes, expected_entries) in cases {
        let dir = tmp("repoint-client-entries");
        let path = dir.join("config");
        if let Some(initial) = initial {
            std::fs::write(&path, initial).unwrap();
        }

        let lines = repoint_client_entries(&[(client(id), path.clone())], Path::new(OLD_EXE), Path::new(NEW_EXE));

        let expected_lines: Vec<String> =
            expected_line.map(|line| line.replace("{path}", &path.display().to_string())).into_iter().collect();
        assert_eq!(lines, expected_lines, "{name}");
        assert_eq!(std::fs::read(&path).ok().as_deref(), expected_bytes, "{name}");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), expected_entries, "{name}");
    }
}
