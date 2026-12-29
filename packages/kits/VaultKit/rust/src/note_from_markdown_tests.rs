// codechi:test zit
use crate::note_from_markdown::note_from_markdown;
use crate::note_ir::{Block, OccurredAt, WikiLink};
use std::collections::HashMap;
use uuid::Uuid;

#[test]
fn nested_note_parses_frontmatter_body_links_and_tags() {
    let note = note_from_markdown(
        "Projects/Alpha/Note.md",
        "---\ncreated: 2024-01-02\ndate: 2023-01-01\ntitle: Example\n---\nSee [[Target|Alias]] and [Other](../Other.md) #topic\n",
    );
    assert_eq!(note.stable_source_key, "Projects/Alpha/Note");
    assert_eq!(note.original_path, "Projects/Alpha");
    assert_eq!(note.frontmatter, HashMap::from([
        ("created".to_owned(), "2024-01-02".to_owned()),
        ("date".to_owned(), "2023-01-01".to_owned()),
        ("title".to_owned(), "Example".to_owned()),
    ]));
    assert_eq!(note.body, vec![Block::markdown("See [[Target|Alias]] and [Other](../Other.md) #topic\n")]);
    assert_eq!(note.links, vec![
        WikiLink::new("Target", Some("Alias".to_owned()), "Target|Alias"),
        WikiLink::new("Other", Some("Other".to_owned()), "Other||../Other.md"),
    ]);
    assert_eq!(note.tags, vec!["topic"]);
    assert_eq!(note.origin_date, Some(OccurredAt::new("2024-01-02")));
}

#[test]
fn root_note_has_empty_original_path() {
    let note = note_from_markdown("Root.md", "Root body");
    assert_eq!(note.stable_source_key, "Root");
    assert_eq!(note.original_path, "");
    assert_eq!(note.body, vec![Block::markdown("Root body")]);
}

#[test]
fn date_is_used_when_created_is_absent() {
    let note = note_from_markdown("Note.md", "---\ndate: 2022-04-05\n---\nBody");
    assert_eq!(note.origin_date, Some(OccurredAt::new("2022-04-05")));
}

#[test]
fn hyphenated_moot_id_is_kept() {
    let note = note_from_markdown("Note.md", "---\nmoot_id: 12345678-1234-5678-9abc-def012345678\n---\nBody");
    assert_eq!(note.moot_id, Some(Uuid::parse_str("12345678-1234-5678-9abc-def012345678").unwrap()));
}

#[test]
fn braced_moot_id_is_dropped() {
    let note = note_from_markdown("Note.md", "---\nmoot_id: {12345678-1234-5678-9abc-def012345678}\n---\nBody");
    assert_eq!(note.moot_id, None);
}
