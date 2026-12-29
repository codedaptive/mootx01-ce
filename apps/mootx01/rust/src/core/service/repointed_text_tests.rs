// codechi:test zut
use super::repointed_text;

const OLD: &str = r"C:\Users\x\AppData\Local\Programs\mootx01\mootx01.exe";
const NEW: &str = r"C:\Users\x\.mootx01\bin\mootx01.exe";

#[test]
fn repointed_text_cases() {
    let cases = [
        ("not named", r#""C:\Users\x\.mootx01\bin\mootx01.exe" serve"#, None),
        ("named once", r#""C:\Users\x\AppData\Local\Programs\mootx01\mootx01.exe" serve"#, Some(r#""C:\Users\x\.mootx01\bin\mootx01.exe" serve"#)),
        ("named twice, mixed case", r"c:\users\X\appdata\local\programs\MOOTX01\mootx01.EXE;C:\Users\x\AppData\Local\Programs\mootx01\mootx01.exe", Some(r"C:\Users\x\.mootx01\bin\mootx01.exe;C:\Users\x\.mootx01\bin\mootx01.exe")),
        ("empty", "", None),
    ];
    for (name, text, expected) in cases {
        assert_eq!(repointed_text(text, OLD, NEW).as_deref(), expected, "{name}");
    }
}
