// codechi:test zut
use super::task_launcher_path;
use std::path::{Path, PathBuf};

#[test]
fn task_launcher_path_cases() {
    let cases = [
        ("daemon", "/home/bob/.config/com.mootx01.ce", "mootx01", "/home/bob/.config/com.mootx01.ce/mootx01.vbs"),
        ("mgr", "/cfg", "mootx01-mgr", "/cfg/mootx01-mgr.vbs"),
    ];
    for (name, dir, task, expected) in cases {
        assert_eq!(task_launcher_path(Path::new(dir), task), PathBuf::from(expected), "{name}");
    }
}
