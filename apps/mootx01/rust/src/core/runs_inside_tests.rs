// codechi:test zut
use super::runs_inside;
use std::path::Path;

const DIR: &str = r"C:\Users\x\AppData\Local\Programs\mootx01";

#[test]
fn runs_inside_cases() {
    let cases = [
        ("exe inside", r"C:\Users\x\AppData\Local\Programs\mootx01\moot-mgr.exe", DIR, true),
        ("quoted in a vbs line", r#"objShell.Run """"C:\Users\x\AppData\Local\Programs\mootx01\moot-mgr.exe"" serve""", 0, True"#, DIR, true),
        ("mixed case and slashes", "c:/users/X/appdata/local/PROGRAMS/mootx01/moot-mgr.exe", DIR, true),
        ("dir with trailing separator", r"C:\x\lib\a.dll", r"C:\x\lib\", true),
        ("sibling prefix", r"C:\Users\x\AppData\Local\Programs\mootx01-old\x.exe", DIR, false),
        ("dir itself", DIR, DIR, false),
        ("elsewhere", r#"//B //Nologo "C:\Users\x\AppData\Local\com.mootx01.ce\mootx01.vbs""#, DIR, false),
        ("unix inside", "/opt/old/lib/libonnxruntime.so", "/opt/old/lib", true),
        ("unix sibling", "/opt/old/lib2/libonnxruntime.so", "/opt/old/lib", false),
        ("empty", "", DIR, false),
    ];
    for (name, text, dir, expected) in cases {
        assert_eq!(runs_inside(text, Path::new(dir)), expected, "{name}");
    }
}
