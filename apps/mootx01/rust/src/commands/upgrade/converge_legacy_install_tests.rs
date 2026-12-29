// codechi:test zit
use super::launcher_runs_inside;
use crate::test_support::ScratchDir;
use std::path::Path;

const INSIDE: &str = "Set objShell = CreateObject(\"wscript.shell\")\r\nobjShell.Run \"\"\"cmd.exe\"\" /c \"\"set MOOTX01_VAULT=1&& \"\"c:\\users\\Bob\\AppData\\Local\\Programs\\MOOTX01\\mootx01.exe\"\" serve --http auto\"\"\", 0, True\r\n";
const NEW_BIN: &str = "Set objShell = CreateObject(\"wscript.shell\")\r\nobjShell.Run \"\"\"cmd.exe\"\" /c \"\"set MOOTX01_VAULT=1&& \"\"C:\\Users\\bob\\.mootx01\\bin\\mootx01.exe\"\" serve --http auto\"\"\", 0, True\r\n";
const SIBLING: &str = "Set objShell = CreateObject(\"wscript.shell\")\r\nobjShell.Run \"\"\"cmd.exe\"\" /c \"\"set MOOTX01_VAULT=1&& \"\"C:\\Users\\bob\\AppData\\Local\\Programs\\mootx01-old\\mootx01.exe\"\" serve --http auto\"\"\", 0, True\r\n";

#[test]
fn launcher_runs_inside_cases() {
    let legacy = Path::new(r"C:\Users\bob").join("AppData").join("Local").join("Programs").join("mootx01");
    let cases = [
        ("names an exe inside legacy", Some(INSIDE), true),
        ("names the new bin exe", Some(NEW_BIN), false),
        ("names a sibling folder sharing the prefix", Some(SIBLING), false),
        ("missing launcher", None, false),
    ];
    for (name, text, expected) in cases {
        let root = ScratchDir::new("launcher-runs-inside");
        std::fs::create_dir_all(&root).unwrap();
        let launcher = root.join("mootx01.vbs");
        if let Some(text) = text { std::fs::write(&launcher, text).unwrap(); }
        assert_eq!(launcher_runs_inside(&launcher, &legacy), Ok(expected), "{name}");
    }
}
