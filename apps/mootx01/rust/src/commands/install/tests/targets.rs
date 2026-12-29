// codechi:test rit
use super::super::*;
use crate::test_support::ScratchDir;
use std::io::Cursor;

#[test]
fn resolve_targets_without_a_prompt_selects_the_detected_clients() {
    let home = ScratchDir::new("mootx01-detected-targets");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::write(home.join(".claude.json"), b"{}").unwrap();
    std::fs::create_dir(home.join(".continue")).unwrap();
    std::fs::create_dir_all(home.join(".vscode/extensions/unrelated.extension-1.0.0")).unwrap();
    let registry: Vec<_> = clients::supported().into_iter()
        .filter(|client| ["claude-code", "cline", "continue"].contains(&client.id))
        .collect();
    let rows: [(&str, bool, bool, &str, bool); 4] = [
        ("yes on a terminal", true, true, "1\n\n", false),
        ("yes off a terminal", true, false, "1\n\n", false),
        ("no yes, off a terminal", false, false, "1\n\n", false),
        ("no yes, on a terminal", false, true, "\n", true),
    ];
    for (name, yes, interactive, input, prompted) in rows {
        let mut output = Vec::new();
        let selected = resolve_targets(&registry, None, yes, interactive, &home,
            &mut Cursor::new(input), &mut output).unwrap();
        assert_eq!(selected.iter().map(|client| client.id).collect::<Vec<_>>(),
            vec!["claude-code", "continue"], "{name}");
        let written = String::from_utf8(output).unwrap();
        if prompted {
            assert!(written.contains("Select agents to configure"), "{name}: {written}");
        } else {
            assert_eq!(written, "", "{name}");
        }
    }
}

#[test]
fn explicit_targets_validate_ids() {
    let reg = clients::supported();
    let home = ScratchDir::new("mootx01-explicit-targets");
    std::fs::create_dir_all(&home).unwrap();
    let ok = resolve_targets(&reg, Some(vec!["claude-code".into(), "cursor".into()]), false, false, &home,
        &mut Cursor::new(""), &mut Vec::new())
        .unwrap();
    assert_eq!(ok.len(), 2);
    let err =
        resolve_targets(&reg, Some(vec!["frobnicator".into()]), false, false, &home,
            &mut Cursor::new(""), &mut Vec::new()).unwrap_err();
    assert!(err.contains("Unknown client id 'frobnicator'"));
}
