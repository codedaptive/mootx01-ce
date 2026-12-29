use std::fs;

use mootx01_cli::core::resident_finding::ResidentFinding;
use mootx01_cli::core::resident_marker::process_start_token;

#[test]
fn reads_absent_garbage_pid_only_and_own_process_marker() {
    let pid = std::process::id();
    let token = process_start_token(pid).expect("the test process has a start token");
    let cases = [
        ("absent", None, ResidentFinding::MarkerAbsent),
        ("garbage", Some("garbage".to_owned()), ResidentFinding::MarkerUnreadable),
        ("pid only", Some("57574\n".to_owned()), ResidentFinding::MarkerWithoutToken { pid: 57574 }),
        ("own process", Some(format!("{pid}\n{token}\n4242\n")), ResidentFinding::NotLive { pid }),
    ];
    for (name, text, expected) in cases {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("estate.pid");
        if let Some(text) = text {
            fs::write(&file, text).unwrap();
        }
        assert_eq!(ResidentFinding::read(&file), expected, "{name}");
    }
}
