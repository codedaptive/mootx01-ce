// codechi:test rit
use std::io::Cursor;

use super::super::*;
use crate::core::clients;

#[test]
fn pick_wired_prompts_only_on_a_terminal_without_yes() {
    let registry: Vec<_> = clients::supported().into_iter()
        .filter(|client| ["claude-code", "cline", "continue"].contains(&client.id))
        .collect();
    let claude_code: Vec<_> = registry.iter().filter(|c| c.id == "claude-code").cloned().collect();
    let rows: [(&str, Vec<_>, bool, bool, &str, Vec<&str>, Option<&str>); 5] = [
        ("yes on a terminal", claude_code.clone(), true, true, "1\n\n", vec!["claude-code"], None),
        ("off a terminal", claude_code.clone(), false, false, "1\n\n", vec!["claude-code"], None),
        ("prompt confirms the wired set", claude_code.clone(), false, true, "\n", vec!["claude-code"],
            Some("   1. [x] Claude Code (wired)\n")),
        ("prompt deselects the wired client", claude_code.clone(), false, true, "1\n\n", vec![],
            Some("   1. [x] Claude Code (wired)\n")),
        ("nothing wired", vec![], false, true, "1\n\n", vec![], None),
    ];
    for (name, wired, yes, interactive, input, expected, shown) in rows {
        let mut output = Vec::new();
        let picked = pick_wired(&registry, wired, yes, interactive, &mut Cursor::new(input), &mut output);
        assert_eq!(picked.iter().map(|c| c.id).collect::<Vec<_>>(), expected, "{name}");
        let text = String::from_utf8(output).unwrap();
        match shown {
            Some(row) => assert!(text.contains(row), "{name}: {text}"),
            None => assert!(text.is_empty(), "{name}: {text}"),
        }
    }
}
