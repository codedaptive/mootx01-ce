// codechi:test zut
use super::super::*;
use super::support::*;

#[test]
fn determine_ingest_action_matches_only_the_exact_location() {
    let mut rows: Vec<(&str, &str, &str, usize, usize)> = vec![
        ("backslash in name", "notes.md", r"harness-import/proj/sub\notes.md", 0, 1),
        ("colon in name", "notes.md", "harness-import/proj/C:notes.md", 0, 1),
        ("no prefix", "notes.md", "proj/notes.md", 0, 1),
        ("exact harness location", "notes.md", "harness/proj/notes.md", 1, 0),
    ];
    #[cfg(unix)]
    rows.extend([
        ("backslash file at its own location", r"sub\notes.md", r"harness-import/proj/sub\notes.md", 1, 0),
        ("colon file at its own location", "C:notes.md", "harness-import/proj/C:notes.md", 1, 0),
    ]);
    let mut failures = Vec::new();
    for (name, fname, location, matched, filed) in rows {
        let dir = tempfile::tempdir().unwrap();
        let memory_dir = dir.path().join("memory");
        fs::create_dir_all(&memory_dir).unwrap();
        fs::write(memory_dir.join(fname), front_matter_inject(SHAPE1_BODY, "row-1")).unwrap();
        let get_resp = get_body(&[("row-1", location, SHAPE1_BODY, "active")]);
        let daemon = MockDaemon::alive(vec![
            (200, get_resp.as_str()),
            (200, r##"{"result":{"content":[{"text":"filed"}]}}"##),
        ]);
        let result = ingest_project(&daemon, 4242, "proj", &memory_dir);
        if (result.matched, result.filed, result.skipped) != (matched, filed, 0) {
            failures.push(format!("{name}: matched {} filed {} skipped {}", result.matched, result.filed, result.skipped));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
