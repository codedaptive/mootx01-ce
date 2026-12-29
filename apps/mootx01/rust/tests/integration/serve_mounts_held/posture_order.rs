//! Real-binary integration test: every mount's posture is resolved before the first mount opens.
//! Integration group: a real `mootx01 serve` child process on real estates and real SQLite files.
use super::support::{open_line, Scratch};

#[test]
fn a_later_mounts_posture_is_resolved_before_the_first_mount_opens() {
    let scratch = Scratch::new();
    scratch.create("served");
    scratch.create("good");
    scratch.create("broken");
    let good = scratch.estate("good");
    let manifest = scratch.estate("broken").join("estate.json");
    std::fs::write(&manifest, b"not json").unwrap();
    let mut child = scratch.serve(&["good", "broken"]);
    let stderr = child.wait_for_skip(Some(&good.join("estate.pid")));
    let skip = format!("mootx01 serve: mount 'broken' skipped: estate encryption posture unavailable: estate manifest refused before the open posture could be decided: estate manifest at {} is unreadable: not a JSON object; remove `--mount broken` from the command.", manifest.display());
    let lines: Vec<_> = stderr.lines().collect();
    let skipped_at = lines.iter().position(|line| *line == skip).expect("broken posture skip line");
    let opened_at = lines.iter().position(|line| *line == open_line(&good)).expect("good mount open line");
    assert!(skipped_at < opened_at, "posture skip must precede the good open:\n{stderr}");
    assert!(!stderr.contains("mootx01 serve fatal"), "stderr:\n{stderr}");
    assert!(good.join("estate.pid").exists());
}
