// codechi:test zut
use super::toml_basic_string;

#[test]
fn toml_basic_string_cases() {
    let cases = [
        ("plain posix path", "/usr/local/bin/mootx01", r#""/usr/local/bin/mootx01""#),
        ("windows backslash path", r"C:\Users\bob\.mootx01\bin\mootx01.exe", r#""C:\\Users\\bob\\.mootx01\\bin\\mootx01.exe""#),
        ("a quote", r#"/home/o"x/mootx01"#, r#""/home/o\"x/mootx01""#),
        ("a newline", "/tmp/a\nb", r#""/tmp/a\u000Ab""#),
    ];
    for (name, text, expected) in cases {
        assert_eq!(toml_basic_string(text), expected, "{name}");
    }
}
