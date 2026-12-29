// codechi:test zut
use super::same_windows_path;

#[test]
fn same_windows_path_cases() {
    let cases = [
        ("identical", r"C:\Users\x\AppData\Local\Programs\mootx01\mootx01.exe", r"C:\Users\x\AppData\Local\Programs\mootx01\mootx01.exe", true),
        ("case differs", r"C:\Users\x\AppData\Local\Programs\mootx01\mootx01.exe", r"c:\users\X\appdata\local\programs\MOOTX01\MOOTX01.EXE", true),
        ("forward slashes", r"C:\Users\x\AppData\Local\Programs\mootx01", "C:/Users/x/AppData/Local/Programs/mootx01", true),
        ("trailing separator", r"C:\Users\x\.mootx01\bin\", r"C:\Users\x\.mootx01\bin", true),
        ("quoted", r#""C:\Users\x\.mootx01\bin\mootx01.exe""#, r"C:\Users\x\.mootx01\bin\mootx01.exe", true),
        ("sibling prefix", r"C:\Users\x\AppData\Local\Programs\mootx01-old", r"C:\Users\x\AppData\Local\Programs\mootx01", false),
        ("different file", r"C:\Users\x\.mootx01\bin\mootai.exe", r"C:\Users\x\.mootx01\bin\mootx01.exe", false),
        ("variable form is not its expansion", r"%LOCALAPPDATA%\Programs\mootx01", r"C:\Users\x\AppData\Local\Programs\mootx01", false),
    ];
    for (name, a, b, expected) in cases {
        assert_eq!(same_windows_path(a, b), expected, "{name}");
    }
}
