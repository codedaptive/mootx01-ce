// codechi:test zut
use crate::read_json_string::read_json_string;

#[test]
fn reads_literal_and_moves_past_closing_quote() {
    let text = r#"x"a\/b\"c\\dé😀"y"#;
    let mut pos = 1;
    assert_eq!(read_json_string(text, &mut pos).as_deref(), Some("a/b\"c\\d\u{e9}\u{1F600}"));
    assert_eq!(&text[pos..], "y");
}

#[test]
fn refuses_what_is_not_a_well_formed_literal() {
    for text in [r#"abc"#, r#""open"#, r#""\x""#, r#""\ud83d""#, r#""\ud83dA""#] {
        assert_eq!(read_json_string(text, &mut 0), None, "{text}");
    }
}

#[test]
fn refuses_raw_control_characters() {
    for text in ["\"a\u{00}b\"", "\"a\nb\"", "\"\tx\"", "\"x\u{1F}\""] {
        assert_eq!(read_json_string(text, &mut 0), None, "{text:?}");
    }
    let mut pos = 0;
    assert_eq!(read_json_string("\"\u{7F}\"", &mut pos).as_deref(), Some("\u{7F}"));
    assert_eq!(pos, 3);
}

#[test]
fn refuses_unicode_escapes_that_are_not_four_hex_digits() {
    for text in [r#""\u+041""#, r#""\uD800\u+C00""#, r#""\u-041""#, r#""\u004""#, r#""\uDC00""#] {
        assert_eq!(read_json_string(text, &mut 0), None, "{text}");
    }
    assert_eq!(read_json_string(r#""A😀""#, &mut 0).as_deref(), Some("A\u{1F600}"));
}
