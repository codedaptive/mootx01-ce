// codechi:test zut
use super::json_string;

#[test]
fn json_string_escapes_per_rfc_8259() {
    let rows: &[(&str, &str)] = &[
        ("", r#""""#),
        ("plain", r#""plain""#),
        ("a\"b", r#""a\"b""#),
        ("a\\b", r#""a\\b""#),
        ("\n", r#""\n""#),
        ("\r", r#""\r""#),
        ("\t", r#""\t""#),
        ("\u{01}", r#""\u0001""#),
        ("\u{1F}", r#""\u001f""#),
        ("\u{7F}", "\"\u{7F}\""),
        ("é", r#""é""#),
        ("😀", r#""😀""#),
        ("C:\\dir\\\"x\"\n", r#""C:\\dir\\\"x\"\n""#),
    ];
    for (input, expected) in rows {
        assert_eq!(json_string(input), *expected, "input {input:?}");
    }
}
