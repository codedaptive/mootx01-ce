// codechi:test zut
use super::PromptAnswer;

#[test]
fn yes_no_rows() {
    let rows = [
        ("y", "y", PromptAnswer::Yes),
        ("upper YES", "YES", PromptAnswer::Yes),
        ("padded yes", " yes ", PromptAnswer::Yes),
        ("tab Y", "\tY", PromptAnswer::Yes),
        ("yeah", "yeah", PromptAnswer::No),
        ("empty", "", PromptAnswer::No),
        ("n", "n", PromptAnswer::No),
        ("all is not yes", "all", PromptAnswer::No),
        ("y then replacement char", "y\u{FFFD}", PromptAnswer::No),
    ];
    for (name, line, expected) in rows {
        assert_eq!(PromptAnswer::yes_no(line), expected, "{name}");
    }
}

#[test]
fn sweep_rows() {
    let rows = [
        ("all", "all", PromptAnswer::All),
        ("upper ALL", "ALL", PromptAnswer::All),
        ("y", "y", PromptAnswer::Yes),
        ("padded yes", " yes ", PromptAnswer::Yes),
        ("n", "n", PromptAnswer::No),
        ("empty", "", PromptAnswer::No),
        ("yeah", "yeah", PromptAnswer::No),
    ];
    for (name, line, expected) in rows {
        assert_eq!(PromptAnswer::sweep(line), expected, "{name}");
    }
}
