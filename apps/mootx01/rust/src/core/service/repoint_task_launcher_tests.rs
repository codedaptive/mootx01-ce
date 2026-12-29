// codechi:test zit
use super::repoint_task_launcher;
use crate::test_support::ScratchDir;
use std::path::Path;

const OLD_EXE: &str = r"C:\Users\bob\AppData\Local\Programs\mootx01\mootx01.exe";
const NEW_EXE: &str = r"C:\Users\bob\.mootx01\bin\mootx01.exe";
const NAMING: &str = "Set objShell = CreateObject(\"wscript.shell\")\r\nobjShell.Run \"\"\"cmd.exe\"\" /c \"\"set MOOTX01_VAULT=1&& set MOOTX01_ENCODE_THREADS=4&& \"\"c:\\users\\Bob\\AppData\\Local\\Programs\\MOOTX01\\mootx01.exe\"\" serve --http auto\"\"\", 0, True\r\n";
const REPOINTED: &str = "Set objShell = CreateObject(\"wscript.shell\")\r\nobjShell.Run \"\"\"cmd.exe\"\" /c \"\"set MOOTX01_VAULT=1&& set MOOTX01_ENCODE_THREADS=4&& \"\"C:\\Users\\bob\\.mootx01\\bin\\mootx01.exe\"\" serve --http auto\"\"\", 0, True\r\n";
const OTHER: &str = "Set objShell = CreateObject(\"wscript.shell\")\r\nobjShell.Run \"\"\"cmd.exe\"\" /c \"\"set MOOTX01_VAULT=0&& set MOOTX01_ENCODE_THREADS=4&& \"\"C:\\Users\\bob\\.mootx01\\bin\\mootx01.exe\"\" serve --http auto\"\"\", 0, True\r\n";

#[test]
fn repoint_task_launcher_cases() {
    let cases = [
        ("names old exe", Some(NAMING), Some(REPOINTED), true),
        ("names another exe", Some(OTHER), Some(OTHER), false),
        ("missing", None, None, false),
    ];
    for (name, initial, expected_text, expected) in cases {
        let root = ScratchDir::new("repoint-launcher");
        std::fs::create_dir_all(&root).unwrap();
        let launcher = root.join("mootx01.vbs");
        if let Some(text) = initial { std::fs::write(&launcher, text).unwrap(); }
        assert_eq!(repoint_task_launcher(&launcher, Path::new(OLD_EXE), Path::new(NEW_EXE)), Ok(expected), "{name}");
        assert_eq!(std::fs::read(&launcher).ok(), expected_text.map(|t| t.as_bytes().to_vec()), "{name}");
    }
}
