// codechi:test rit
use super::super::*;
use super::support::*;
use std::io::Cursor;

#[test]
fn ask_restore_project_answers() {
    let rows: [(&str, bool, &str); 2] = [
        ("y\n", true, "  Restore 2 memory file(s) to project 'p'? [y/N] "),
        ("n\n", false, "  Restore 2 memory file(s) to project 'p'? [y/N]   Skipped 'p'\n"),
    ];
    for (input, expected, expected_out) in rows {
        let mut answers = Cursor::new(input.as_bytes());
        let mut out = Vec::new();
        let got = ask_restore_project("p", 2, &mut answers, &mut out);
        assert_eq!(got, expected, "row {input:?}");
        assert_eq!(String::from_utf8(out).unwrap(), expected_out, "row {input:?}");
    }
}

#[test]
fn restore_memories_asks_once_per_project() {
    let daemon = three_project_daemon();
    let dir = tempfile::tempdir().unwrap();
    let claude_dir = dir.path().join("claude");
    let mut answers = Cursor::new(b"n\ny\n".as_slice());
    let mut out = Vec::new();

    let summary = restore_memories(&daemon, 4242, &mut answers, &mut out, false, false, false, &claude_dir);

    assert_eq!(
        String::from_utf8(out).unwrap(),
        "  Restore 1 memory file(s) to project 'Zed'? [y/N]   Skipped 'Zed'\n  Restore 2 memory file(s) to project 'alpha'? [y/N] "
    );
    assert!(!claude_dir.join("projects/Zed").exists());
    let alpha = claude_dir.join("projects/alpha/memory");
    assert!(alpha.join("a.md").exists());
    assert!(alpha.join("b.md").exists());
    assert_eq!(summary.as_deref(), Some("Restore complete: restored 2, skipped 0, failed 0"));
}

#[test]
fn restore_memories_restore_all_reads_nothing() {
    let daemon = three_project_daemon();
    let dir = tempfile::tempdir().unwrap();
    let claude_dir = dir.path().join("claude");
    let mut answers = Cursor::new(b"n\nn\n".as_slice());
    let mut out = Vec::new();

    let summary = restore_memories(&daemon, 4242, &mut answers, &mut out, true, false, false, &claude_dir);

    assert_eq!(summary.as_deref(), Some("Restore complete: restored 3, skipped 0, failed 0"));
    assert!(claude_dir.join("projects/alpha/memory/a.md").exists());
    assert!(claude_dir.join("projects/alpha/memory/b.md").exists());
    assert!(claude_dir.join("projects/Zed/memory/z.md").exists());
    assert!(out.is_empty());
    assert_eq!(answers.position(), 0);
}

#[test]
fn restore_memories_yes_reads_nothing() {
    let daemon = three_project_daemon();
    let dir = tempfile::tempdir().unwrap();
    let claude_dir = dir.path().join("claude");
    let mut answers = Cursor::new(b"n\nn\n".as_slice());
    let mut out = Vec::new();

    let summary = restore_memories(&daemon, 4242, &mut answers, &mut out, false, true, false, &claude_dir);

    assert_eq!(summary.as_deref(), Some("Restore complete: restored 3, skipped 0, failed 0"));
    assert!(claude_dir.join("projects/alpha/memory/a.md").exists());
    assert!(claude_dir.join("projects/alpha/memory/b.md").exists());
    assert!(claude_dir.join("projects/Zed/memory/z.md").exists());
    assert!(out.is_empty());
    assert_eq!(answers.position(), 0);
}

#[test]
fn restore_memories_no_restore_makes_no_call() {
    let daemon = three_project_daemon();
    let dir = tempfile::tempdir().unwrap();
    let claude_dir = dir.path().join("claude");
    let mut answers = Cursor::new(b"y\n".as_slice());
    let mut out = Vec::new();

    let summary = restore_memories(&daemon, 4242, &mut answers, &mut out, false, false, true, &claude_dir);

    assert_eq!(summary, None);
    assert!(call_names(&daemon).is_empty());
    assert_eq!(answers.position(), 0);
    assert_eq!(String::from_utf8(out).unwrap(), "  Restore skipped (--no-restore).\n");
}

#[test]
fn offer_restore_answers() {
    let skipped = "\n  Restore skipped (--no-restore).\n";
    let unreachable = "\nNote: daemon not reachable \u{2014} cannot offer estate restore.\nEstate memories remain in the estate and can be recalled with moot_memory_search.\n";
    let restored = "\nChecking estate for memories to restore...\n  Restore 1 memory file(s) to project 'alpha'? [y/N] Restore complete: restored 1, skipped 0, failed 0\n";
    let list_resp = list_body(&["id-a"], false, None);
    let get_resp = get_body(&[("id-a", "harness-import/alpha/a.md", "alpha\n", "active")]);
    let rows: [(&str, MockDaemon, bool, &str, usize, &[&str], u64); 4] = [
        ("no_restore, daemon up", MockDaemon::alive(vec![]), true, skipped, 0, &[], 0),
        ("no_restore, daemon down", MockDaemon::dead(), true, skipped, 0, &[], 0),
        ("restore, daemon down", MockDaemon::dead(), false, unreachable, 1, &[], 0),
        ("restore, daemon up", MockDaemon::alive(vec![(200, list_resp.as_str()), (200, get_resp.as_str())]), false, restored, 1, &["moot_memory_list", "moot_memory_get"], 2),
    ];
    for (label, daemon, no_restore, expected_out, expected_alive_calls, expected_calls, expected_read) in rows {
        let dir = tempfile::tempdir().unwrap();
        let mut answers = Cursor::new(b"y\n".as_slice());
        let mut out = Vec::new();

        let result = offer_restore(&daemon, 4242, &mut answers, &mut out, false, false, no_restore, dir.path());

        assert!(result.is_ok(), "row {label}");
        assert_eq!(String::from_utf8(out).unwrap(), expected_out, "row {label}");
        assert_eq!(daemon.alive_calls.load(std::sync::atomic::Ordering::SeqCst), expected_alive_calls, "row {label}");
        assert_eq!(call_names(&daemon), expected_calls, "row {label}");
        assert_eq!(answers.position(), expected_read, "row {label}");
    }
}
