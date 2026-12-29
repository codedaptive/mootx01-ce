// codechi:test zit
use super::super::test_support::{NEW_EXE, OLD_EXE};
use super::repointed_command_line;

#[test]
fn repointed_command_line_cases() {
    let cases = [
        (
            "toml basic string",
            r#"command = "C:\Users\bob\AppData\Local\Programs\mootx01\mootx01.exe""#,
            "",
            '=',
            Some(r#"command = "C:\\Users\\bob\\.mootx01\\bin\\mootx01.exe""#),
        ),
        (
            "toml escaped string",
            r#"command = "C:\\Users\\bob\\AppData\\Local\\Programs\\mootx01\\mootx01.exe""#,
            "",
            '=',
            Some(r#"command = "C:\\Users\\bob\\.mootx01\\bin\\mootx01.exe""#),
        ),
        (
            "literal string, other case and slashes, trailing comment",
            "command='c:/users/BOB/appdata/local/programs/mootx01/MOOTX01.EXE' # old",
            "",
            '=',
            Some(r"command='C:\Users\bob\.mootx01\bin\mootx01.exe' # old"),
        ),
        (
            "yaml plain scalar",
            r"    command: C:\Users\bob\AppData\Local\Programs\mootx01\mootx01.exe",
            "    ",
            ':',
            Some(r"    command: C:\Users\bob\.mootx01\bin\mootx01.exe"),
        ),
        ("another exe", r#"command = "C:\tools\mootx01.exe""#, "", '=', None),
        (
            "another key",
            r#"cmd = "C:\Users\bob\AppData\Local\Programs\mootx01\mootx01.exe""#,
            "",
            '=',
            None,
        ),
        (
            "deeper yaml key",
            r"      command: C:\Users\bob\AppData\Local\Programs\mootx01\mootx01.exe",
            "    ",
            ':',
            None,
        ),
    ];
    for (name, line, indent, separator, expected) in cases {
        assert_eq!(
            repointed_command_line(line, indent, separator, OLD_EXE, NEW_EXE).as_deref(),
            expected,
            "{name}"
        );
    }
}
