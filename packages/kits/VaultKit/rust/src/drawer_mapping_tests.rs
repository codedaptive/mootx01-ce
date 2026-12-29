// codechi:test rit
// Unit tests of the drawer_mapping folder. Past the 150-line limit because
// this is the folder's one test file (a test file may hold up to 300 lines).

use super::*;
use crate::note_ir::NoteIR;
use locus_kit::drawer_operational::CaptureChannel;
use uuid::Uuid;

#[test]
fn lineage_id_is_deterministic() {
    let a1 = DrawerMapping::lineage_id("Area/Note");
    let a2 = DrawerMapping::lineage_id("Area/Note");
    let b = DrawerMapping::lineage_id("Area/Other");
    assert_eq!(a1, a2, "same key must produce same lineage_id");
    assert_ne!(a1, b, "distinct keys must produce distinct lineage_ids");
}

#[test]
fn lineage_id_empty_key() {
    // The empty string leaves h at the FNV-1a offset basis — must not panic.
    let id = DrawerMapping::lineage_id("");
    assert_eq!(id, DrawerMapping::lineage_id(""));
}

#[test]
fn ms_to_iso8601_round_trips() {
    // 1700000000 seconds = 2023-11-14T22:13:20.000Z
    let ms = 1_700_000_000_i64 * 1000 + 123;
    let s = ms_to_iso8601(ms);
    assert!(s.ends_with('Z'));
    assert!(s.contains('T'));
    assert!(s.contains('.'));
    let back = iso8601_to_ms(&s).expect("should parse back");
    assert_eq!(back, ms);
}

#[test]
fn slug_from_heading() {
    let id = "12345678-0000-0000-0000-000000000001";
    assert_eq!(
        DrawerMapping::slug("# My Note Title\nbody text", id),
        "my-note-title"
    );
}

#[test]
fn slug_from_first_line_no_heading() {
    let id = "12345678-0000-0000-0000-000000000001";
    assert_eq!(
        DrawerMapping::slug("Hello World!", id),
        "hello-world"
    );
}

#[test]
fn slug_punctuation_collapse() {
    let id = "12345678-0000-0000-0000-000000000001";
    assert_eq!(
        DrawerMapping::slug("A note: with 'special' chars!", id),
        "a-note-with-special-chars"
    );
}

#[test]
fn slug_empty_content_produces_uuid_prefix() {
    let id = "12345678-0000-0000-0000-000000000001";
    let result = DrawerMapping::slug("   ", id);
    assert!(result.starts_with("note-"), "expected 'note-' prefix, got: {result}");
}

#[test]
fn slug_heading_on_any_line_wins() {
    // A heading on line 2 overrides a non-heading first line.
    let id = "12345678-0000-0000-0000-000000000001";
    assert_eq!(
        DrawerMapping::slug("intro\n# Real Title\n", id),
        "real-title"
    );
}

/// A frontmatter `addedBy` naming the JSON or palace importer is stored as
/// [`DEFAULT_ADDED_BY`], so the re-imported drawer matches the vault-import
/// rule; any other actor is kept, and an absent one takes the mapping's.
/// The tunnel sites use the same function.
#[test]
fn an_importer_actor_in_frontmatter_is_stored_as_the_vault_import_default() {
    use std::collections::HashMap;
    use crate::note_ir::Block;
    use locus_kit::vault_import_rule::{matches, JSON_IMPORTER_ACTOR, PALACE_IMPORTER_ACTOR};

    let mapping = DrawerMapping::new("configured-actor", "model-v1");
    let note = |added_by: Option<&str>| {
        let mut frontmatter = HashMap::new();
        frontmatter.insert("room".to_owned(), "r".to_owned());
        if let Some(actor) = added_by { frontmatter.insert("addedBy".to_owned(), actor.to_owned()); }
        NoteIR::new("k", vec![Block::markdown("x")], frontmatter, vec![], vec![], "", None, None)
    };
    let imported = CaptureChannel::ImportedFile.raw_value();
    for importer in [JSON_IMPORTER_ACTOR, PALACE_IMPORTER_ACTOR] {
        let (frame, _) = mapping.make_capture_frame(&note(Some(importer)), "x");
        assert_eq!(frame.added_by, DEFAULT_ADDED_BY, "{importer}");
        assert!(matches(imported, Some(&frame.added_by)), "{importer}");
        assert_eq!(imported_actor(Some(&importer.to_owned()), "fallback"), DEFAULT_ADDED_BY);
    }
    assert_eq!(mapping.make_capture_frame(&note(Some("claude")), "x").0.added_by, "claude");
    assert_eq!(mapping.make_capture_frame(&note(None), "x").0.added_by, "configured-actor");
}

#[test]
fn moot_id_wins_over_fnv_in_make_capture_frame() {
    use std::collections::HashMap;
    use crate::note_ir::Block;

    let mapping = DrawerMapping::new("tester", "model-v1");
    let lineage = Uuid::parse_str("aaaaaaaa-0000-0000-0000-000000000001").unwrap();
    let mut frontmatter = HashMap::new();
    frontmatter.insert("room".to_owned(), "r".to_owned());
    frontmatter.insert("moot_id".to_owned(), lineage.to_string());

    let note = NoteIR::with_moot_id(
        "some/other/path",
        vec![Block::markdown("content")],
        frontmatter,
        vec![],
        vec![],
        "",
        None,
        None,
        Some(lineage),
    );
    let (frame, _) = mapping.make_capture_frame(&note, "content");
    assert_eq!(
        frame.lineage_id,
        Some(lineage),
        "moot_id must override the FNV hash"
    );
}

fn frame_lineage_with_frontmatter_moot_id(value: &str) -> Option<Uuid> {
    use std::collections::HashMap;
    use crate::note_ir::Block;

    let mut frontmatter = HashMap::new();
    frontmatter.insert("room".to_owned(), "inbox".to_owned());
    frontmatter.insert("moot_id".to_owned(), value.to_owned());
    let note = NoteIR::with_moot_id(
        "inbox/my-note", vec![Block::markdown("content")], frontmatter,
        vec![], vec![], "inbox", None, None, None,
    );
    DrawerMapping::new("tester", "model-v1").make_capture_frame(&note, "content").0.lineage_id
}

#[test]
fn simple_frontmatter_moot_id_falls_back_to_fnv() {
    assert_eq!(frame_lineage_with_frontmatter_moot_id("abcdef123456789abcdef123456789ab"),
        Some(DrawerMapping::lineage_id("inbox/my-note")));
}

#[test]
fn braced_frontmatter_moot_id_falls_back_to_fnv() {
    assert_eq!(frame_lineage_with_frontmatter_moot_id("{abcdef12-3456-789a-bcde-f123456789ab}"),
        Some(DrawerMapping::lineage_id("inbox/my-note")));
}

#[test]
fn urn_frontmatter_moot_id_falls_back_to_fnv() {
    assert_eq!(frame_lineage_with_frontmatter_moot_id("urn:uuid:abcdef12-3456-789a-bcde-f123456789ab"),
        Some(DrawerMapping::lineage_id("inbox/my-note")));
}

#[test]
fn uppercase_hyphenated_frontmatter_moot_id_is_frame_lineage() {
    assert_eq!(frame_lineage_with_frontmatter_moot_id("ABCDEF12-3456-789A-BCDE-F123456789AB"),
        Some(Uuid::from_u128(0xabcdef123456789abcdef123456789ab)));
}

#[test]
fn absent_moot_id_falls_back_to_fnv() {
    use std::collections::HashMap;
    use crate::note_ir::Block;

    let mapping = DrawerMapping::new("tester", "model-v1");
    let mut frontmatter = HashMap::new();
    frontmatter.insert("room".to_owned(), "inbox".to_owned());

    let note = NoteIR::new(
        "inbox/my-note",
        vec![Block::markdown("some human note")],
        frontmatter,
        vec![],
        vec![],
        "inbox",
        None,
        None,
    );
    let (frame, _) = mapping.make_capture_frame(&note, "some human note");
    let expected = DrawerMapping::lineage_id("inbox/my-note");
    assert_eq!(
        frame.lineage_id,
        Some(expected),
        "absent moot_id must fall back to FNV derivation"
    );
}
