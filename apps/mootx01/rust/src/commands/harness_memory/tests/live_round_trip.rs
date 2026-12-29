//! Tests: The opt-in live round trip against a scratch daemon.

use super::super::*;

// ── Live round trip (opt-in: MOOT_HARNESS_LIVE_PORT) ─────────────────────

#[test]
#[ignore]
fn live_round_trip_against_scratch_daemon() {
    let Some(port) = std::env::var("MOOT_HARNESS_LIVE_PORT").ok().and_then(|p| p.parse::<u16>().ok()) else {
        println!("LIVE ROUND TRIP skipped: MOOT_HARNESS_LIVE_PORT not set");
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let claude_dir = dir.path().join("claude");

    let before = estate_list(&LiveDaemon, port, "harness").expect("live list before");
    let mut before_ids: Vec<String> = before.iter().map(|r| r.id.clone()).collect();
    before_ids.sort();
    before_ids.dedup();
    let by_id: std::collections::HashMap<&str, &EstateRecord> = before.iter().map(|r| (r.id.as_str(), r)).collect();

    let summary = restore_memories(&LiveDaemon, port, &mut std::io::empty(), &mut std::io::sink(), true, false, false, &claude_dir);
    let mut seen = std::collections::HashSet::new();
    let in_class: Vec<&EstateRecord> = before
        .iter()
        .filter(|r| !r.is_superseded && matches!(r.location.split('/').next(), Some("harness" | "harness-import")))
        .filter(|r| seen.insert(r.id.as_str()))
        .collect();
    let well_formed = in_class
        .iter()
        .filter(|r| {
            let segments: Vec<&str> = r.location.split('/').collect();
            segments.len() == 3
                && matches!(segments[0], "harness" | "harness-import")
                && segments[1..].iter().all(|s| {
                    !s.is_empty() && !s.starts_with('.') && !s.contains("..") && !s.contains('\\') && !s.contains(':')
                })
        })
        .count();
    let skipped = in_class.len() - well_formed;

    let mut restored = 0usize;
    let mut regenerated = 0usize;
    let mut slug_dirs = Vec::new();
    for project in fs::read_dir(claude_dir.join("projects")).unwrap().flatten() {
        let memory_dir = project.path().join("memory");
        let slug = project.file_name().to_string_lossy().into_owned();
        for entry in fs::read_dir(&memory_dir).unwrap().flatten() {
            let text = fs::read_to_string(entry.path()).unwrap();
            match front_matter_strip(&text) {
                (Some(id), body) => {
                    let record = by_id.get(id.as_str()).unwrap_or_else(|| panic!("restored id {id} not in before set"));
                    assert_eq!(body, record.content, "restored body differs for {id}");
                    restored += 1;
                }
                (None, body) => {
                    assert_eq!(entry.file_name(), "MEMORY.md", "only a regenerated index lacks an id");
                    assert_eq!(
                        front_matter_strip_field(&body, FRONT_MATTER_GENERATED_INDEX_KEY).0.as_deref(),
                        Some("true"),
                        "a regenerated index carries the generated marker"
                    );
                    regenerated += 1;
                }
            }
        }
        slug_dirs.push((slug, memory_dir));
    }
    assert_eq!(restored, well_formed, "every well-formed in-class row is restored");
    assert_eq!(summary, Some(format!("Restore complete: restored {restored}, skipped {skipped}, failed 0")));

    let mut matched = 0usize;
    let mut filed = 0usize;
    let mut discarded_indexes = 0usize;
    for (slug, memory_dir) in &slug_dirs {
        let r = ingest_project(&LiveDaemon, port, slug, memory_dir);
        assert!(r.skip_reasons.is_empty(), "skips for {slug}: {:?}", r.skip_reasons);
        matched += r.matched;
        filed += r.filed;
        discarded_indexes += r.discarded_indexes;
    }
    assert_eq!(matched, restored, "every restored file re-ingests as a match");
    assert_eq!(discarded_indexes, regenerated, "every regenerated index is discarded");
    assert_eq!(filed, 0, "nothing is filed twice");

    let after = estate_list(&LiveDaemon, port, "harness").expect("live list after");
    let mut after_ids: Vec<String> = after.iter().map(|r| r.id.clone()).collect();
    after_ids.sort();
    after_ids.dedup();
    assert_eq!(after_ids, before_ids, "the id set is unchanged by disable + re-enable");
    let mut locations: Vec<&str> = after.iter().map(|r| r.location.as_str()).collect();
    locations.sort();
    let unique = locations.len();
    locations.dedup();
    assert_eq!(locations.len(), unique, "no duplicate locations after the round trip");
    println!(
        "LIVE ROUND TRIP {port}: before={} after={} restored={restored} matched={matched} discarded_indexes={discarded_indexes} ids={}",
        before_ids.len(),
        after_ids.len(),
        after_ids.join(",")
    );
    if before_ids.len() > 200 {
        assert!(restored > 200, "a wing over one page must restore past the first page");
    }
}
