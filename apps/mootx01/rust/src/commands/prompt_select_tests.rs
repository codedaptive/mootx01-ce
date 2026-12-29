// codechi:test rit
use std::io::{BufReader, Cursor, Read};

use super::prompt_select;
use crate::core::clients;
use crate::test_support::{FailingReader, picker_frame};

#[test]
fn prompt_select_reads_toggles_and_confirms() {
    let registry: Vec<_> = clients::supported().into_iter()
        .filter(|client| ["claude-code", "cline", "continue"].contains(&client.id))
        .collect();
    let preselected = [true, false, true];
    let rows: [(&str, &str, &[u8], Vec<&str>, &[&str]); 9] = [
        ("empty line keeps the preselection", " (detected)", b"\n", vec!["claude-code", "continue"], &["x x"]),
        ("1 toggles row 1 off", " (detected)", b"1\n\n", vec!["continue"], &["x x", "  x"]),
        ("a selects all", " (detected)", b"a\n\n", vec!["claude-code", "cline", "continue"], &["x x", "xxx"]),
        ("EOF confirms the preselection", " (detected)", b"", vec!["claude-code", "continue"], &["x x"]),
        ("wired tag labels the preselected rows", " (wired)", b"\n", vec!["claude-code", "continue"], &["x x"]),
        ("wired 1 toggles row 1 off", " (wired)", b"1\n\n", vec!["continue"], &["x x", "  x"]),
        ("wired a selects all", " (wired)", b"a\n\n", vec!["claude-code", "cline", "continue"], &["x x", "xxx"]),
        ("wired EOF confirms the preselection", " (wired)", b"", vec!["claude-code", "continue"], &["x x"]),
        ("non-UTF-8 byte is a word and never ends the prompt", " (detected)", b"\xff\n", vec!["claude-code", "continue"],
            &["x x", "x x"]),
    ];
    for (name, tag, input, expected, marks) in rows {
        let mut output = Vec::new();
        let picked = prompt_select(&registry, &preselected, tag, &mut Cursor::new(input), &mut output);
        assert_eq!(picked.iter().map(|c| c.id).collect::<Vec<_>>(), expected, "{name}");
        let text = String::from_utf8(output).unwrap();
        let frames: String = marks.iter().map(|m| picker_frame(tag, m)).collect();
        assert_eq!(text, frames, "{name}");
    }
}

#[test]
fn prompt_select_confirms_on_read_error() {
    let registry: Vec<_> = clients::supported().into_iter()
        .filter(|client| ["claude-code", "cline", "continue"].contains(&client.id))
        .collect();
    let mut input = BufReader::new(Cursor::new(b"1\n".to_vec()).chain(FailingReader));
    let picked = prompt_select(&registry, &[true, false, true], " (detected)", &mut input, &mut Vec::new());
    assert_eq!(picked.iter().map(|c| c.id).collect::<Vec<_>>(), vec!["continue"]);
}
