// codechi:test zut
use crate::read_json_number::read_json_number;

#[test]
fn reads_literal_text_and_moves_past_it() {
    for (text, number, rest) in [
        ("0,", "0", ","),
        ("-0]", "-0", "]"),
        ("7.0}", "7.0", "}"),
        ("1e400 ", "1e400", " "),
        ("-1E+400", "-1E+400", ""),
        ("1e-400x", "1e-400", "x"),
        ("01", "0", "1"),
        ("0.1234567890123456789012345678901234567890", "0.1234567890123456789012345678901234567890", ""),
    ] {
        let mut pos = 0;
        assert_eq!(read_json_number(text, &mut pos).as_deref(), Some(number), "{text}");
        assert_eq!(&text[pos..], rest, "{text}");
    }
}

#[test]
fn keeps_a_400_digit_integer_whole() {
    let text = "9".repeat(400);
    let mut pos = 0;
    assert_eq!(read_json_number(&text, &mut pos), Some(text.clone()));
    assert_eq!(pos, 400);
}

#[test]
fn starts_at_the_given_position() {
    let text = r#"{"n":-12.5e3}"#;
    let mut pos = 5;
    assert_eq!(read_json_number(text, &mut pos).as_deref(), Some("-12.5e3"));
    assert_eq!(pos, 12);
}

#[test]
fn refuses_what_is_not_a_well_formed_literal() {
    for text in ["", "-", "+1", ".5", "1.", "1.e5", "1e", "1e+", "-x", "NaN", "Infinity", "-Infinity", "\u{e9}"] {
        let mut pos = 0;
        assert_eq!(read_json_number(text, &mut pos), None, "{text}");
        assert_eq!(pos, 0, "{text}");
    }
}
