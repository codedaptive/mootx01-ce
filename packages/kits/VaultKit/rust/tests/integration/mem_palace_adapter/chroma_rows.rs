//! Chroma rows (drawers, diary entries, closets) map field for field.

use super::support::{fixture_notes, fm, note};
use vault_kit::{Block, FactIR, SourceRef};

// MARK: - Store 1: chroma rows

#[test]
fn full_drawer_row_verbatim_frontmatter_placement_entities_facts_source() {
    let notes = fixture_notes();
    let n = note("drawer_alpha_0001", &notes);
    assert_eq!(n.kind, "drawer");
    assert_eq!(n.body, vec![Block::markdown("Alpha decision content with detail.")]);
    // Frontmatter keys VERBATIM — no prefixes; numerics in SQLite's own
    // text form (the cross-port float determinism anchor).
    assert_eq!(
        n.frontmatter,
        fm(&[
            ("wing", "mootx01"),
            ("hall", "hall_general"),
            ("room", "decisions"),
            ("filed_at", "2026-05-04T19:58:47.837740"),
            ("source_file", "notes/alpha.md"),
            ("source_mtime", "1746678432.25"),
            ("chunk_index", "0"),
            ("added_by", "skippy"),
            ("normalize_version", "3"),
            ("entities", "Fleet;Skippy"),
        ])
    );
    assert_eq!(n.path_components, vec!["mootx01", "hall_general", "decisions"]);
    assert_eq!(n.original_path, "mootx01/hall_general/decisions");
    // filed_at normalized: microseconds truncated to milliseconds, UTC.
    assert_eq!(
        n.origin_date.as_ref().map(|d| d.iso8601.as_str()),
        Some("2026-05-04T19:58:47.837Z")
    );
    assert_eq!(n.source, Some(SourceRef::new("notes/alpha.md", "", None, None)));
    // entities → one mention fact per name, anchored to this note.
    assert_eq!(
        n.facts,
        vec![
            FactIR::new("Fleet", "mentioned_in", "drawer_alpha_0001"),
            FactIR::new("Skippy", "mentioned_in", "drawer_alpha_0001"),
        ]
    );
    assert!(n.links.is_empty());
    assert!(n.tags.is_empty());
    assert!(n.scope.is_empty());
    assert!(n.moot_id.is_none());
}

#[test]
fn diary_row_kind_diary_entry_diary_keys_verbatim() {
    let notes = fixture_notes();
    let n = note("diary_fulcrum_0002", &notes);
    assert_eq!(n.kind, "diary_entry");
    assert_eq!(n.frontmatter.get("type").map(String::as_str), Some("diary_entry"));
    assert_eq!(n.frontmatter.get("date").map(String::as_str), Some("2026-05-08"));
    assert_eq!(n.frontmatter.get("agent").map(String::as_str), Some("skippy"));
    assert_eq!(n.frontmatter.get("topic").map(String::as_str), Some("handoff"));
    assert_eq!(
        n.origin_date.as_ref().map(|d| d.iso8601.as_str()),
        Some("2026-05-08T04:27:12.542Z")
    );
    assert_eq!(n.path_components, vec!["fulcrum", "hall_diary", "diary"]);
    assert!(n.source.is_none());
}

#[test]
fn minimal_drawer_row_no_hall_current_timestamp_filed_at_shape() {
    let notes = fixture_notes();
    let n = note("drawer_min_0003", &notes);
    assert_eq!(n.kind, "drawer");
    assert_eq!(n.path_components, vec!["mootx01", "storage"]);
    assert_eq!(n.original_path, "mootx01/storage");
    // " " separator normalized to "T", fraction synthesized.
    assert_eq!(
        n.origin_date.as_ref().map(|d| d.iso8601.as_str()),
        Some("2026-04-28T02:48:07.000Z")
    );
    assert!(n.facts.is_empty());
}

#[test]
fn closet_rows_kind_closet_summary_drawer_count_rides_verbatim() {
    let notes = fixture_notes();
    let clarity = note("closet_clarity_0004", &notes);
    assert_eq!(clarity.kind, "closet_summary");
    assert_eq!(clarity.frontmatter.get("drawer_count").map(String::as_str), Some("12"));
    assert_eq!(
        clarity.body.first().map(|b| b.text.as_str()),
        Some("clarity|Fleet|summary of twelve drawers")
    );

    let entities = note("closet_entities_0005", &notes);
    assert_eq!(entities.kind, "closet_summary");
    assert_eq!(
        entities.facts,
        vec![
            FactIR::new("Not", "mentioned_in", "closet_entities_0005"),
            FactIR::new("Skippy", "mentioned_in", "closet_entities_0005"),
        ]
    );
    // Microsecond fraction truncates, not rounds: .000001 → .000.
    assert_eq!(
        entities.origin_date.as_ref().map(|d| d.iso8601.as_str()),
        Some("2026-05-01T00:00:00.000Z")
    );
}
