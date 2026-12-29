// codechi:test rit
use super::super::*;
use super::support::*;

type CountRow = (&'static str, Option<Vec<&'static str>>, Vec<(&'static str, &'static str, &'static str, &'static str)>, &'static str, Option<&'static str>, &'static str);

#[test]
fn restore_memories_counts() {
    let rows: [CountRow; 5] = [
        ("collision", Some(vec!["c1"]), vec![("c1", "harness-import/slug/note.md", "body\n", "active")],
            "y\n", Some("projects/slug/memory/note.md"), "Restore complete: restored 0, skipped 1, failed 0"),
        ("unparsed in-class rows, deduplicated first", Some(vec!["u1", "u2", "u3", "ok"]), vec![
            ("u1", "harness", "x\n", "active"),
            ("u2", "harness/slug", "x\n", "active"),
            ("u2", "harness/slug", "x\n", "active"),
            ("u3", "harness-import/a/b/c.md", "x\n", "active"),
            ("ok", "harness/slug/ok.md", "x\n", "active"),
        ], "y\n", None, "Restore complete: restored 1, skipped 3, failed 0"),
        ("enumeration failure", None, vec![], "", None, "Restore complete: restored 0, skipped 0, failed 1"),
        ("declined projects not counted", Some(vec!["id-a", "id-z"]), vec![
            ("id-a", "harness-import/alpha/a.md", "a\n", "active"),
            ("id-z", "harness/Zed/z.md", "z\n", "active"),
        ], "n\nn\n", None, "Restore complete: restored 0, skipped 0, failed 0"),
        ("zero rows", Some(vec![]), vec![], "", None, "Restore complete: restored 0, skipped 0, failed 0"),
    ];
    for (label, list, records, answers, existing, expected) in rows {
        let dir = tempfile::tempdir().unwrap();
        let claude_dir = dir.path().join("claude");
        if let Some(rel) = existing {
            let path = claude_dir.join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, b"local\n").unwrap();
        }
        let list_resp = list.map(|ids| list_body(&ids, false, None));
        let get_resp = get_body(&records);
        let daemon = match &list_resp {
            Some(list) => MockDaemon::alive(vec![(200, list.as_str()), (200, get_resp.as_str())]),
            None => MockDaemon::alive(vec![(200, ESTATE_UNAVAILABLE_FRAME)]),
        };
        let mut answers = std::io::Cursor::new(answers.as_bytes());

        let mut out = Vec::new();

        let summary = restore_memories(&daemon, 4242, &mut answers, &mut out, false, false, false, &claude_dir);

        assert_eq!(summary.as_deref(), Some(expected), "row {label}");
        let out = String::from_utf8(out).unwrap();
        let listing_failures: Vec<&str> = out.lines().filter(|l| l.contains("could not be listed")).collect();
        let expected_failures: &[&str] = if list_resp.is_none() {
            &["  ✗ estate memories could not be listed: refused (estate_unavailable): estate unavailable"]
        } else {
            &[]
        };
        assert_eq!(listing_failures, expected_failures, "row {label}");
    }
}
