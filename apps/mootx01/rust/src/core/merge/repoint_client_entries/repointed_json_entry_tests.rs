// codechi:test zit
use serde_json::json;

use super::super::test_support::{NEW_EXE, OLD_EXE};
use super::repointed_json_entry;

#[test]
fn repointed_json_entry_cases() {
    let cases = [
        (
            "command string",
            json!({ "command": r"c:/users/bob/appdata/local/programs/mootx01/MOOTX01.exe", "args": ["proxy"], "env": { "MOOTX01_VAULT": "0" } }),
            Some(json!({ "command": NEW_EXE, "args": ["proxy"], "env": { "MOOTX01_VAULT": "0" } })),
        ),
        (
            "opencode command vector",
            json!({ "type": "local", "command": [OLD_EXE, "serve"], "environment": { "MOOTX01_HTTP_PORT": "" } }),
            Some(json!({ "type": "local", "command": [NEW_EXE, "serve"], "environment": { "MOOTX01_HTTP_PORT": "" } })),
        ),
        ("another exe", json!({ "command": r"C:\tools\mootx01.exe", "args": [] }), None),
        ("http entry", json!({ "type": "http", "url": "http://127.0.0.1:7777/mcp" }), None),
    ];
    for (name, entry, expected) in cases {
        assert_eq!(repointed_json_entry(&entry, OLD_EXE, NEW_EXE), expected, "{name}");
    }
}
