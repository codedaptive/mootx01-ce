// codechi:test rit
//! Tests: `ingest_project`: filing, matching and leaving memory files.

use super::super::*;
use super::support::*;

// ── Ingest with mock daemon ───────────────────────────────────────────────

#[test]
fn ingest_project_files_and_removes_on_success() {
    let dir = tempfile::tempdir().unwrap();
    let memory_dir = dir.path().join("memory");
    fs::create_dir_all(&memory_dir).unwrap();
    fs::write(memory_dir.join("note.md"), b"# A note\n").unwrap();
    fs::write(memory_dir.join("MEMORY.md"), b"# Index\n").unwrap();

    // Files without a front-matter id go straight to estate_file: one call
    // each. Both calls succeed.
    let daemon = MockDaemon::alive(vec![
        (200, r#"{"result":{"content":[{"text":"ok"}]}}"#),
        (200, r#"{"result":{"content":[{"text":"ok"}]}}"#),
    ]);

    let result = ingest_project(&daemon, 4242, "slug", &memory_dir);
    assert_eq!(result.filed, 2);
    assert_eq!(result.removed, 2);
    assert_eq!(result.skipped, 0);
    // Source files must be removed (MOVE semantics).
    assert!(!memory_dir.join("note.md").exists());
    assert!(!memory_dir.join("MEMORY.md").exists());
}

#[test]
fn ingest_project_leaves_source_when_estate_write_fails() {
    let dir = tempfile::tempdir().unwrap();
    let memory_dir = dir.path().join("memory");
    fs::create_dir_all(&memory_dir).unwrap();
    fs::write(memory_dir.join("note.md"), b"important\n").unwrap();

    // No front-matter id → CreateFresh with no lookup; estate_file: 500 → failure.
    let daemon = MockDaemon::alive(vec![
        (500, "internal error"), // file → fail
    ]);

    let result = ingest_project(&daemon, 4242, "slug", &memory_dir);
    assert_eq!(result.filed, 0);
    assert_eq!(result.removed, 0);
    assert_eq!(result.skipped, 1);
    // Source file must survive.
    assert!(memory_dir.join("note.md").exists());
}

#[test]
fn ingest_project_drops_hidden_and_dotdot_names_silently() {
    let dir = tempfile::tempdir().unwrap();
    let memory_dir = dir.path().join("memory");
    fs::create_dir_all(&memory_dir).unwrap();
    fs::write(memory_dir.join(".hidden"), b"secret\n").unwrap();
    fs::write(memory_dir.join("a..b"), b"z\n").unwrap();
    fs::write(memory_dir.join("visible.md"), b"ok\n").unwrap();

    let daemon = MockDaemon::alive(vec![
        (200, r#"{"result":{"content":[{"text":"ok"}]}}"#),
    ]);

    let result = ingest_project(&daemon, 4242, "slug", &memory_dir);
    assert_eq!(result.filed, 1);
    assert_eq!(result.skipped, 0);
    assert!(result.skip_reasons.is_empty(), "{:?}", result.skip_reasons);
    assert!(memory_dir.join(".hidden").exists());
    assert!(memory_dir.join("a..b").exists());
}

#[test]
fn ingest_project_matches_unchanged_restored_file() {
    // A file restored by disable carries its id; the row's content is the
    // same, so the file is removed and the estate sees one get and nothing else.
    let dir = tempfile::tempdir().unwrap();
    let memory_dir = dir.path().join("memory");
    fs::create_dir_all(&memory_dir).unwrap();
    fs::write(memory_dir.join("note.md"), front_matter_inject(SHAPE1_BODY, "drawer-abc")).unwrap();

    let get_resp = get_body(&[("drawer-abc", "harness-import/slug/note.md", SHAPE1_BODY, "active")]);
    let daemon = MockDaemon::alive(vec![(200, &get_resp)]);

    let result = ingest_project(&daemon, 4242, "slug", &memory_dir);
    assert_eq!(result.matched, 1);
    assert_eq!(result.removed, 1);
    assert_eq!(result.filed, 0);
    assert_eq!(result.skipped, 0);
    assert!(!memory_dir.join("note.md").exists(), "matched file must be removed");

    let calls = daemon.calls.lock().unwrap();
    assert_eq!(calls.len(), 1, "matched path: exactly one estate call");
    assert_eq!(calls[0]["params"]["name"], "moot_memory_get");
    assert_eq!(calls[0]["params"]["arguments"]["memory_id"], "drawer-abc");
}

#[test]
fn ingest_project_files_fresh_when_restored_content_changed() {
    // Same id, content edited on disk: the row is left untouched and the
    // stripped body is filed as its own new row, one moot_file_memory call.
    let dir = tempfile::tempdir().unwrap();
    let memory_dir = dir.path().join("memory");
    fs::create_dir_all(&memory_dir).unwrap();
    let changed = SHAPE1_BODY.replace("body\n", "body edited on disk\n");
    fs::write(memory_dir.join("note.md"), front_matter_inject(&changed, "drawer-abc")).unwrap();

    let get_resp = get_body(&[("drawer-abc", "harness-import/slug/note.md", SHAPE1_BODY, "active")]);
    let daemon = MockDaemon::alive(vec![
        (200, &get_resp),
        (200, r##"{"result":{"content":[{"text":"filed"}]}}"##),
    ]);

    let result = ingest_project(&daemon, 4242, "slug", &memory_dir);
    assert_eq!(result.filed, 1);
    assert_eq!(result.removed, 1);
    assert_eq!(result.matched, 0);
    assert_eq!(result.skipped, 0);
    assert!(!memory_dir.join("note.md").exists());

    assert_eq!(call_names(&daemon), ["moot_memory_get", "moot_file_memory"]);
    let calls = daemon.calls.lock().unwrap();
    let file_args = &calls[1]["params"]["arguments"];
    assert_eq!(file_args["location"], "harness-import/slug/note.md");
    assert_eq!(file_args["content"], changed, "filed content is the stripped body, no id header");
    assert_eq!(file_args["subject"], extract_subject(&changed, "note.md"));
    assert!(calls.iter().all(|c| c["params"]["name"] != "moot_update_memory"), "no mutation on a changed file");
}

#[test]
fn ingest_project_failed_filing_on_changed_content_leaves_file_and_touches_no_row() {
    // Filing the changed body fails: the old row was never touched (no
    // supersede happened), so there is nothing to roll back. The file stays.
    let dir = tempfile::tempdir().unwrap();
    let memory_dir = dir.path().join("memory");
    fs::create_dir_all(&memory_dir).unwrap();
    let changed = SHAPE1_BODY.replace("body\n", "body edited on disk\n");
    let on_disk = front_matter_inject(&changed, "drawer-abc");
    fs::write(memory_dir.join("note.md"), &on_disk).unwrap();

    let get_resp = get_body(&[("drawer-abc", "harness-import/slug/note.md", SHAPE1_BODY, "active")]);
    let daemon = MockDaemon::alive(vec![
        (200, &get_resp),
        (500, "internal error"),
    ]);

    let result = ingest_project(&daemon, 4242, "slug", &memory_dir);
    assert_eq!(result.skipped, 1);
    assert_eq!(result.filed, 0);
    assert_eq!(result.removed, 0);
    assert_eq!(fs::read_to_string(memory_dir.join("note.md")).unwrap(), on_disk, "file stays on disk untouched");

    assert_eq!(call_names(&daemon), ["moot_memory_get", "moot_file_memory"]);
    let calls = daemon.calls.lock().unwrap();
    assert!(calls.iter().all(|c| c["params"]["name"] != "moot_update_memory"), "the old row is never mutated");
}

#[test]
fn ingest_project_files_fresh_when_id_is_unknown() {
    // The id in the file answers memory_not_found (row gone or superseded): file fresh.
    let dir = tempfile::tempdir().unwrap();
    let memory_dir = dir.path().join("memory");
    fs::create_dir_all(&memory_dir).unwrap();
    fs::write(memory_dir.join("note.md"), front_matter_inject(SHAPE1_BODY, "drawer-gone")).unwrap();

    let daemon = MockDaemon::alive(vec![
        (200, MEMORY_NOT_FOUND_FRAME),
        (200, r##"{"result":{"content":[{"text":"filed"}]}}"##),
    ]);

    let result = ingest_project(&daemon, 4242, "slug", &memory_dir);
    assert_eq!(result.filed, 1);
    assert_eq!(result.matched, 0);
    assert_eq!(result.skipped, 0);
    assert_eq!(call_names(&daemon), ["moot_memory_get", "moot_file_memory"]);
    let calls = daemon.calls.lock().unwrap();
    assert_eq!(calls[1]["params"]["arguments"]["content"], SHAPE1_BODY, "filed body carries no id header");
    assert!(calls.iter().all(|c| c["params"]["name"] != "moot_update_memory"), "no mutation on a fresh file");
}

#[test]
fn ingest_project_skips_file_when_row_lookup_is_refused() {
    // Any refusal other than memory_not_found means the row could not be read:
    // the file stays on disk and nothing is filed (no blind duplicate).
    let dir = tempfile::tempdir().unwrap();
    let memory_dir = dir.path().join("memory");
    fs::create_dir_all(&memory_dir).unwrap();
    let on_disk = front_matter_inject(SHAPE1_BODY, "drawer-abc");
    fs::write(memory_dir.join("note.md"), &on_disk).unwrap();

    let daemon = MockDaemon::alive(vec![(200, ESTATE_UNAVAILABLE_FRAME)]);
    let result = ingest_project(&daemon, 4242, "slug", &memory_dir);
    assert_eq!(result.skipped, 1);
    assert_eq!(result.filed, 0);
    assert_eq!(result.matched, 0);
    assert!(result.skip_reasons[0].contains("Estate lookup failed"), "{:?}", result.skip_reasons);
    assert!(result.skip_reasons[0].starts_with("  fail note.md: "), "{:?}", result.skip_reasons);
    assert_eq!(fs::read_to_string(memory_dir.join("note.md")).unwrap(), on_disk);
    assert_eq!(call_names(&daemon), ["moot_memory_get"], "the lookup is the only call");
}

#[test]
fn ingest_project_files_fresh_without_front_matter_id() {
    // A file that never left the estate (no id) is filed as-is in one call.
    let dir = tempfile::tempdir().unwrap();
    let memory_dir = dir.path().join("memory");
    fs::create_dir_all(&memory_dir).unwrap();
    fs::write(memory_dir.join("note.md"), SHAPE1_BODY).unwrap();

    let daemon = MockDaemon::alive(vec![(200, r##"{"result":{"content":[{"text":"filed"}]}}"##)]);
    let result = ingest_project(&daemon, 4242, "slug", &memory_dir);
    assert_eq!(result.filed, 1);
    assert_eq!(result.removed, 1);
    assert_eq!(result.matched, 0);

    let calls = daemon.calls.lock().unwrap();
    assert_eq!(calls.len(), 1, "no id: exactly one call, the filing");
    assert_eq!(calls[0]["params"]["name"], "moot_file_memory");
    assert_eq!(calls[0]["params"]["arguments"]["content"], SHAPE1_BODY, "content unchanged");
}

#[test]
fn ingest_project_matches_capture_born_harness_row_by_identity() {
    // A row born in the estate lives at harness/<slug>/<file>. Restored and
    // re-ingested, it matches by (slug, filename), not by location class.
    let dir = tempfile::tempdir().unwrap();
    let memory_dir = dir.path().join("memory");
    fs::create_dir_all(&memory_dir).unwrap();
    fs::write(memory_dir.join("note.md"), front_matter_inject(SHAPE1_BODY, "cap-1")).unwrap();

    let get_resp = get_body(&[("cap-1", "harness/slug/note.md", SHAPE1_BODY, "active")]);
    let daemon = MockDaemon::alive(vec![(200, get_resp.as_str())]);
    let result = ingest_project(&daemon, 4242, "slug", &memory_dir);
    assert_eq!(result.matched, 1);
    assert_eq!(result.filed, 0);
    assert!(!memory_dir.join("note.md").exists(), "matched file removed");
    assert_eq!(call_names(&daemon), ["moot_memory_get"], "one call, no mutation");

    // Changed body: the new content is filed fresh at the row's own harness/
    // location, one moot_file_memory call, the old row left untouched.
    fs::create_dir_all(&memory_dir).unwrap();
    let changed = SHAPE1_BODY.replace("body\n", "body edited on disk\n");
    fs::write(memory_dir.join("note.md"), front_matter_inject(&changed, "cap-1")).unwrap();
    let daemon = MockDaemon::alive(vec![
        (200, get_resp.as_str()),
        (200, r##"{"result":{"content":[{"text":"filed"}]}}"##),
    ]);
    let result = ingest_project(&daemon, 4242, "slug", &memory_dir);
    assert_eq!(result.filed, 1);
    assert_eq!(call_names(&daemon), ["moot_memory_get", "moot_file_memory"]);
    let calls = daemon.calls.lock().unwrap();
    assert_eq!(calls[1]["params"]["arguments"]["location"], "harness/slug/note.md", "a harness/ row stays a harness/ row");
    assert_eq!(calls[1]["params"]["arguments"]["content"], changed);
}

#[test]
fn ingest_project_fails_subdirectory_as_unreadable_file() {
    let dir = tempfile::tempdir().unwrap();
    let memory_dir = dir.path().join("memory");
    fs::create_dir_all(memory_dir.join("sub")).unwrap();
    let daemon = MockDaemon::alive(vec![]);

    let result = ingest_project(&daemon, 4242, "slug", &memory_dir);
    assert_eq!(result.skipped, 1);
    assert_eq!(result.filed, 0);
    assert!(result.skip_reasons[0].starts_with("  fail sub: Could not read file: "), "{:?}", result.skip_reasons);
    assert!(memory_dir.join("sub").is_dir());
}
