// codechi:test zut
use super::trim_optional_whitespace;

#[test]
fn trims_space_and_tab_from_both_ends() {
    assert_eq!(trim_optional_whitespace(" \tvalue\t "), "value");
    assert_eq!(trim_optional_whitespace("value"), "value");
    assert_eq!(trim_optional_whitespace(" \t "), "");
}

#[test]
fn keeps_other_whitespace_and_inner_space() {
    for kept in ["\u{a0}", "\u{2000}", "\u{3000}", "\n", "\r", "\u{b}", "\u{c}"] {
        let text = format!("{kept}value{kept}");
        assert_eq!(trim_optional_whitespace(&format!(" {text}\t")), text, "{kept:?}");
    }
    assert_eq!(trim_optional_whitespace(" a \t b "), "a \t b");
}
