// codechi:test rit
//! Tests: Restore to disk, the regenerated MEMORY.md index, and re-ingest.

use super::super::*;
use super::support::*;

// ── Regenerated MEMORY.md index: marked at disable, discarded at enable ───

/// The bytes `regenerate_memory_index` writes for restored `a.md` and
/// `b.md`.
const GENERATED_INDEX_AB: &str =
    "---\nmetadata:\n  moot_generated_index: true\n---\n# Memory Index\n\n- [a.md](a.md)\n- [b.md](b.md)\n";

#[test]
fn regenerated_index_bytes_are_pinned() {
    let dir = tempfile::tempdir().unwrap();
    let claude_dir = dir.path().join("claude");
    let memory_dir = claude_dir.join("projects").join("slug").join("memory");
    fs::create_dir_all(&memory_dir).unwrap();
    // Locations arrive in the estate's order; the index is byte-ordered.
    let locations = vec![
        "harness-import/slug/b.md".to_string(),
        "harness-import/slug/a.md".to_string(),
    ];
    regenerate_memory_index(&claude_dir, &locations);
    assert_eq!(fs::read_to_string(memory_dir.join("MEMORY.md")).unwrap(), GENERATED_INDEX_AB);
    assert_eq!(
        front_matter_strip_field(GENERATED_INDEX_AB, FRONT_MATTER_GENERATED_INDEX_KEY),
        (Some("true".to_string()), "# Memory Index\n\n- [a.md](a.md)\n- [b.md](b.md)\n".to_string())
    );
    assert_eq!(front_matter_strip(GENERATED_INDEX_AB).0, None, "a regenerated index carries no estate id");
}

#[test]
fn regenerated_index_is_discarded_on_reingest_not_filed() {
    // Rows a.md and b.md, no MEMORY.md row: restore writes both files with
    // their ids plus the marked index. Re-enable matches the two rows and
    // discards the index without an estate call, so the row count is
    // unchanged by the cycle.
    let dir = tempfile::tempdir().unwrap();
    let claude_dir = dir.path().join("claude");
    let memory_dir = claude_dir.join("projects").join("slug").join("memory");
    let list_resp = list_body(&["id-a", "id-b"], false, None);
    let get_resp = get_body(&[
        ("id-a", "harness-import/slug/a.md", "alpha\n", "active"),
        ("id-b", "harness-import/slug/b.md", "beta\n", "active"),
    ]);
    let daemon = MockDaemon::alive(vec![(200, list_resp.as_str()), (200, get_resp.as_str())]);

    let summary = restore_memories(&daemon, 4242, &mut std::io::empty(), &mut std::io::sink(), true, false, false, &claude_dir);
    assert_eq!(summary.as_deref(), Some("Restore complete: restored 2, skipped 0, failed 0"));
    let mut names: Vec<String> = fs::read_dir(&memory_dir).unwrap().flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    assert_eq!(names, ["MEMORY.md", "a.md", "b.md"]);
    assert_eq!(fs::read_to_string(memory_dir.join("MEMORY.md")).unwrap(), GENERATED_INDEX_AB);
    assert_eq!(fs::read_to_string(memory_dir.join("a.md")).unwrap(), front_matter_inject("alpha\n", "id-a"));

    // Re-enable. Files are processed in byte order: MEMORY.md, a.md, b.md.
    // The index makes no estate call; each row is looked up once.
    let get_a = get_body(&[("id-a", "harness-import/slug/a.md", "alpha\n", "active")]);
    let get_b = get_body(&[("id-b", "harness-import/slug/b.md", "beta\n", "active")]);
    let daemon = MockDaemon::alive(vec![(200, get_a.as_str()), (200, get_b.as_str())]);
    let result = ingest_project(&daemon, 4242, "slug", &memory_dir);
    assert_eq!(result.matched, 2);
    assert_eq!(result.discarded_indexes, 1);
    assert_eq!(result.filed, 0);
    assert_eq!(result.removed, 3);
    assert_eq!(result.skipped, 0);
    assert!(result.skip_reasons.is_empty(), "{:?}", result.skip_reasons);
    let names = call_names(&daemon);
    assert_eq!(names, ["moot_memory_get", "moot_memory_get"]);
    assert!(!names.iter().any(|n| n == "moot_file_memory" || n == "moot_update_memory"));
    assert!(!memory_dir.exists(), "emptied memory dir is removed");
}

#[test]
fn authored_memory_index_without_markers_files_as_list() {
    // A hand-written MEMORY.md has neither an id nor the generated marker:
    // it files fresh with kind "list".
    let dir = tempfile::tempdir().unwrap();
    let memory_dir = dir.path().join("memory");
    fs::create_dir_all(&memory_dir).unwrap();
    fs::write(memory_dir.join("MEMORY.md"), b"# Memory Index\n\n- [note.md](note.md)\n").unwrap();
    let daemon = MockDaemon::alive(vec![(200, r#"{"result":{"content":[{"text":"ok"}]}}"#)]);

    let result = ingest_project(&daemon, 4242, "slug", &memory_dir);
    assert_eq!(result.filed, 1);
    assert_eq!(result.discarded_indexes, 0);
    assert_eq!(result.removed, 1);
    assert_eq!(call_names(&daemon), ["moot_file_memory"]);
    let calls = daemon.calls.lock().unwrap();
    let args = &calls[0]["params"]["arguments"];
    assert_eq!(args["kind"], "list");
    assert_eq!(args["content"], "# Memory Index\n\n- [note.md](note.md)\n");
    drop(calls);
    assert!(!memory_dir.join("MEMORY.md").exists());
}

// ── Restore: rows untouched, files carry ids, re-ingest matches ──────────

#[test]
fn restore_leaves_rows_unchanged_and_reingest_matches() {
    let dir = tempfile::tempdir().unwrap();
    let claude_dir = dir.path().join("claude");
    let memory_dir = claude_dir.join("projects").join("slug").join("memory");
    let index_body = "# Memory Index\n";
    let list_resp = list_body(&["id-index", "id-note"], false, None);
    let get_resp = get_body(&[
        ("id-index", "harness-import/slug/MEMORY.md", index_body, "active"),
        ("id-note", "harness-import/slug/note.md", SHAPE1_BODY, "active"),
    ]);
    let daemon = MockDaemon::alive(vec![(200, list_resp.as_str()), (200, get_resp.as_str())]);

    let summary = restore_memories(&daemon, 4242, &mut std::io::empty(), &mut std::io::sink(), true, false, false, &claude_dir);
    assert_eq!(summary.as_deref(), Some("Restore complete: restored 2, skipped 0, failed 0"));
    assert!(
        !call_names(&daemon).iter().any(|n| n == "moot_update_memory"),
        "restore never mutates an estate row"
    );
    assert_eq!(
        fs::read_to_string(memory_dir.join("MEMORY.md")).unwrap(),
        front_matter_inject(index_body, "id-index")
    );
    assert_eq!(
        fs::read_to_string(memory_dir.join("note.md")).unwrap(),
        front_matter_inject(SHAPE1_BODY, "id-note")
    );

    // Re-enable: the same rows are still active, so every file matches.
    // Files are processed in name order: MEMORY.md, then note.md.
    let get_index = get_body(&[("id-index", "harness-import/slug/MEMORY.md", index_body, "active")]);
    let get_note = get_body(&[("id-note", "harness-import/slug/note.md", SHAPE1_BODY, "active")]);
    let daemon = MockDaemon::alive(vec![(200, get_index.as_str()), (200, get_note.as_str())]);
    let result = ingest_project(&daemon, 4242, "slug", &memory_dir);
    assert_eq!(result.matched, 2);
    assert_eq!(result.filed, 0);
    assert_eq!(result.removed, 2);
    assert_eq!(result.skipped, 0);
    assert_eq!(call_names(&daemon), ["moot_memory_get", "moot_memory_get"]);
    assert!(!memory_dir.exists(), "emptied memory dir is removed");
}

#[test]
fn restore_refuses_to_overwrite_an_existing_file() {
    let dir = tempfile::tempdir().unwrap();
    let claude_dir = dir.path().join("claude");
    let memory_dir = claude_dir.join("projects/slug/memory");
    fs::create_dir_all(&memory_dir).unwrap();
    let existing = memory_dir.join("note.md");
    fs::write(&existing, b"local edits must survive\n").unwrap();
    let list_response = list_body(&["id-note"], false, None);
    let get_response = get_body(&[("id-note", "harness-import/slug/note.md", SHAPE1_BODY, "active")]);
    let daemon = MockDaemon::alive(vec![(200, list_response.as_str()), (200, get_response.as_str())]);

    let summary = restore_memories(&daemon, 4242, &mut std::io::empty(), &mut std::io::sink(), true, false, false, &claude_dir);

    assert_eq!(fs::read(&existing).unwrap(), b"local edits must survive\n");
    assert_eq!(summary.as_deref(), Some("Restore complete: restored 0, skipped 1, failed 0"));
    assert_eq!(call_names(&daemon), ["moot_memory_list", "moot_memory_get"]);
    assert_eq!(fs::read_dir(&memory_dir).unwrap().count(), 1,
        "a collision does not generate an index or another restored file");
}

#[test]
fn restore_restarts_enumeration_on_stale_cursor() {
    // page1, then a cursor_stale refusal on the second page, then the full
    // run again: every record lands on disk and the retry starts without a cursor.
    let (ids, bodies) = two_page_run();
    let mut queue = vec![
        (200, PAGE1_FIXTURE),
        (200, CURSOR_STALE_FRAME),
        (200, PAGE1_FIXTURE),
        (200, PAGE2_FIXTURE),
    ];
    queue.extend(bodies.iter().map(|b| (200, b.as_str())));
    let daemon = MockDaemon::alive(queue);
    let dir = tempfile::tempdir().unwrap();
    let claude_dir = dir.path().join("claude");

    let summary = restore_memories(&daemon, 4242, &mut std::io::empty(), &mut std::io::sink(), true, false, false, &claude_dir);
    assert_eq!(summary.as_deref(), Some("Restore complete: restored 207, skipped 0, failed 0"));

    let memory_dir = claude_dir.join("projects").join("bigslug").join("memory");
    let mut with_id = std::collections::HashSet::new();
    let mut regenerated = Vec::new();
    for entry in fs::read_dir(&memory_dir).unwrap().flatten() {
        let text = fs::read_to_string(entry.path()).unwrap();
        match front_matter_strip(&text).0 {
            Some(id) => { with_id.insert(id); }
            None => regenerated.push(entry.file_name().to_string_lossy().into_owned()),
        }
    }
    assert_eq!(with_id.len(), 207, "one file per record, each carrying its id");
    assert!(ids.iter().all(|id| with_id.contains(id)), "every listed id reached disk");
    assert!(regenerated.iter().all(|f| f == "MEMORY.md"), "only the regenerated index lacks an id: {regenerated:?}");

    let calls = daemon.calls.lock().unwrap();
    let list_frames: Vec<&Value> = calls.iter().filter(|c| c["params"]["name"] == "moot_memory_list").collect();
    assert_eq!(list_frames.len(), 4, "page1, stale page2, page1 again, page2");
    assert!(list_frames[1]["params"]["arguments"].get("cursor").is_some(), "second frame carried the cursor");
    assert!(list_frames[2]["params"]["arguments"].get("cursor").is_none(), "restart begins without a cursor");
    assert!(list_frames[3]["params"]["arguments"].get("cursor").is_some());
    assert!(!calls.iter().any(|c| c["params"]["name"] == "moot_update_memory"));
}

#[test]
fn restore_fails_closed_when_batch_get_is_refused() {
    let list_resp = list_body(&["a", "b", "c"], false, None);
    let daemon = MockDaemon::alive(vec![(200, list_resp.as_str()), (200, MEMORY_NOT_FOUND_FRAME)]);
    let dir = tempfile::tempdir().unwrap();
    let claude_dir = dir.path().join("claude");

    let summary = restore_memories(&daemon, 4242, &mut std::io::empty(), &mut std::io::sink(), true, false, false, &claude_dir);
    assert_eq!(summary.as_deref(), Some("Restore complete: restored 0, skipped 0, failed 1"));
    assert!(!claude_dir.exists(), "zero files written");
    assert_eq!(call_names(&daemon), ["moot_memory_list", "moot_memory_get"]);
}

#[test]
fn discover_restore_records_returns_every_in_class_row_once() {
    let list_resp = list_body(&["d1", "d2", "d3", "d4", "d5", "d6"], false, None);
    let get_resp = get_body(&[
        ("d1", "harness-import/slug/note.md", "c", "active"),
        ("d2", "harness/slug/captured.md", "c", "active"),
        ("d3", "harnessless/slug/other.md", "c", "active"),
        ("d4", "harness/slug", "c", "active"),
        ("d5", "harness", "c", "active"),
        ("d6", "harness/slug/old.md", "c", "superseded"),
        ("d4", "harness/slug", "c", "active"),
    ]);
    let daemon = MockDaemon::alive(vec![(200, list_resp.as_str()), (200, get_resp.as_str())]);
    let records = discover_restore_records(&daemon, 4242).expect("discover ok");
    let ids: Vec<&str> = records.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, ["d1", "d2", "d4", "d5"]);
    assert_eq!(call_names(&daemon), ["moot_memory_list", "moot_memory_get"]);
}
