// codechi:test zut
use super::user_path_with;
use std::path::Path;

const OLD: [&str; 2] = [r"C:\Users\x\AppData\Local\Programs\mootx01", r"%LOCALAPPDATA%\Programs\mootx01"];
const NEW: &str = r"C:\Users\x\.mootx01\bin";

#[test]
fn user_path_with_cases() {
    let cases = [
        ("old in the middle", r"C:\Windows;C:\Users\x\AppData\Local\Programs\mootx01;C:\Tools", r"C:\Windows;C:\Users\x\.mootx01\bin;C:\Tools"),
        ("old absent", r"C:\Windows;C:\Tools", r"C:\Windows;C:\Tools;C:\Users\x\.mootx01\bin"),
        ("new already present", r"C:\Windows;c:\users\x\.mootx01\bin\", r"C:\Windows;c:\users\x\.mootx01\bin\"),
        ("new present after old", r"C:\Users\x\AppData\Local\Programs\mootx01;C:\Windows;C:\Users\x\.mootx01\bin", r"C:\Users\x\.mootx01\bin;C:\Windows"),
        ("old in two cases", r"C:\Windows;C:\Users\x\AppData\Local\Programs\mootx01\;C:\Tools;c:/users/X/appdata/local/programs/MOOTX01", r"C:\Windows;C:\Users\x\.mootx01\bin;C:\Tools"),
        ("unexpanded form", r"C:\Windows;%LOCALAPPDATA%\Programs\mootx01;%USERPROFILE%\tools", r"C:\Windows;C:\Users\x\.mootx01\bin;%USERPROFILE%\tools"),
        ("both forms", r"%localappdata%\Programs\mootx01\;C:\Windows;C:\Users\x\AppData\Local\Programs\mootx01", r"C:\Users\x\.mootx01\bin;C:\Windows"),
        ("empty entries dropped", r"C:\Windows;;C:\Tools;", r"C:\Windows;C:\Tools;C:\Users\x\.mootx01\bin"),
        ("empty path", "", r"C:\Users\x\.mootx01\bin"),
    ];
    for (name, path_value, expected) in cases {
        assert_eq!(user_path_with(path_value, &OLD, Path::new(NEW)), expected, "{name}");
    }
}
