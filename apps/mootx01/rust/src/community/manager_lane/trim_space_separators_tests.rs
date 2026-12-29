// codechi:test zut
use super::trim_space_separators;

#[test]
fn trims_tab_and_every_space_separator() {
    for space in ["\t", " ", "\u{a0}", "\u{1680}", "\u{2000}", "\u{2005}", "\u{200a}", "\u{202f}", "\u{205f}", "\u{3000}"] {
        assert_eq!(trim_space_separators(&format!("{space}value{space}")), "value", "{space:?}");
    }
}

#[test]
fn keeps_line_breaks_and_inner_space() {
    assert_eq!(trim_space_separators("\nvalue\r"), "\nvalue\r");
    assert_eq!(trim_space_separators(" a b "), "a b");
    assert_eq!(trim_space_separators("\u{200b}value"), "\u{200b}value");
}
