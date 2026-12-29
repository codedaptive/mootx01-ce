// codechi:test zit
//! Unit tests of the obsidian_adapter pieces: rendering, frontmatter, links, tags and relative paths.
//! Over 150 lines: the tests of one folder share one test file until it passes 300.

use super::*;
use super::resolve_standard_md_link::relative_md_path;
use crate::note_ir::{Block, NoteIR, WikiLink};
use std::collections::HashMap;

#[test]
fn heading_is_not_tag() {
    let tags = parse_tags("# Heading\nText #realtag here");
    assert_eq!(tags, vec!["realtag"]);
}

#[test]
fn split_frontmatter_no_fence_returns_whole_as_body() {
    let (fm, body) = split_frontmatter("No frontmatter here.");
    assert!(fm.is_empty());
    assert_eq!(body, "No frontmatter here.");
}

#[test]
fn split_frontmatter_unterminated_fence_is_body() {
    let raw = "---\nkey: val\nno closing fence";
    let (fm, body) = split_frontmatter(raw);
    assert!(fm.is_empty());
    assert_eq!(body, raw);
}

// MARK: - OKF tests

#[test]
fn okf_type_mapping() {
    assert_eq!(okf_type("note"), "Note");
    assert_eq!(okf_type("fact"), "Fact");
    assert_eq!(okf_type("journal"), "Journal");
    assert_eq!(okf_type("flashcard"), "Flashcard");
    assert_eq!(okf_type("task"), "Task");
}

#[test]
fn okf_default_emits_type_key() {
    // A note rendered in OKF mode must carry `type:` in frontmatter.
    let note = NoteIR::with_moot_id(
        "TestNote".to_owned(),
        vec![Block::markdown("Body.".to_owned())],
        HashMap::new(),
        vec![],
        vec![],
        "".to_owned(),
        None,
        None,
        None,
    );
    let out = render(&note, false, &HashMap::new());
    assert!(out.contains("type: Note"), "OKF default must emit type: key, got: {out}");
}

#[test]
fn okf_default_emits_frontmatter_tags() {
    let note = NoteIR::with_moot_id(
        "TaggedNote".to_owned(),
        vec![Block::markdown("Body.".to_owned())],
        HashMap::new(),
        vec![],
        vec!["swift".to_owned(), "testing".to_owned()],
        "".to_owned(),
        None,
        None,
        None,
    );
    let out = render(&note, false, &HashMap::new());
    assert!(out.contains("tags:"), "OKF default must emit frontmatter tags: key");
    assert!(out.contains("swift"), "swift tag must appear in frontmatter tags");
    assert!(out.contains("testing"), "testing tag must appear");
}

#[test]
fn pure_obsidian_mode_still_emits_type_and_tags() {
    let note = NoteIR::with_moot_id(
        "MyNote".to_owned(),
        vec![Block::markdown("Body.".to_owned())],
        HashMap::new(),
        vec![],
        vec!["alpha".to_owned()],
        "".to_owned(),
        None,
        None,
        None,
    );
    let out = render(&note, true, &HashMap::new());
    assert!(out.contains("type: Note"), "pure-Obsidian mode must still emit type:");
    assert!(out.contains("tags:"), "pure-Obsidian mode must still emit frontmatter tags:");
}

#[test]
fn okf_default_emits_standard_md_links() {
    // Estate-origin note whose links live in note.links (not in body).
    let note = NoteIR::with_moot_id(
        "Folder/Alpha".to_owned(),
        vec![Block::markdown("Body text.".to_owned())],
        HashMap::new(),
        vec![WikiLink::new("Beta", None, "Beta")],
        vec![],
        "Folder".to_owned(),
        None,
        None,
        None,
    );
    let key_by_name: HashMap<String, String> =
        [("Beta".to_owned(), "Folder/Beta".to_owned())].into_iter().collect();
    let out = render(&note, false, &key_by_name);
    assert!(out.contains("[Beta](Beta.md)"), "OKF mode must emit standard-md link, got: {out}");
    assert!(!out.contains("[[Beta]]"), "OKF mode must NOT emit wikilink");
}

#[test]
fn pure_obsidian_mode_emits_wikilinks() {
    let note = NoteIR::with_moot_id(
        "Folder/Alpha".to_owned(),
        vec![Block::markdown("Body text.".to_owned())],
        HashMap::new(),
        vec![WikiLink::new("Beta", Some("see beta".to_owned()), "Beta|see beta")],
        vec![],
        "Folder".to_owned(),
        None,
        None,
        None,
    );
    let out = render(&note, true, &HashMap::new());
    assert!(out.contains("[[Beta|see beta]]"), "pure-Obsidian mode must emit wikilink");
    assert!(!out.contains("[see beta]("), "pure-Obsidian mode must NOT emit standard-md link");
}

#[test]
fn parse_standard_md_links_basic() {
    let body = "See [Alpha](notes/Alpha.md) and [Organic Chemistry](chem/Organic-Chemistry.md).";
    let links = parse_standard_md_links(body);
    assert_eq!(links.len(), 2);
    assert!(links.iter().any(|l| l.target == "Alpha"));
    assert!(links.iter().any(|l| l.target == "Organic-Chemistry"));
}

#[test]
fn parse_standard_md_links_skips_external() {
    let body = "See [example](https://example.com/page.md) for details.";
    let links = parse_standard_md_links(body);
    assert!(links.is_empty(), "external http links must not be parsed as local note links");
}

#[test]
fn parse_all_links_unifies_and_deduplicates() {
    let body = "[[Alpha]] and [Beta](Beta.md) and [[Alpha]]";
    let links = parse_all_links(body);
    let targets: Vec<_> = links.iter().map(|l| l.target.as_str()).collect();
    assert!(targets.contains(&"Alpha"));
    assert!(targets.contains(&"Beta"));
    let alpha_count = targets.iter().filter(|&&t| t == "Alpha").count();
    assert_eq!(alpha_count, 1, "duplicates must be removed");
}

#[test]
fn relative_md_path_from_root() {
    assert_eq!(relative_md_path("", "notes/Alpha.md"), "notes/Alpha.md");
}

#[test]
fn relative_md_path_same_folder() {
    assert_eq!(relative_md_path("Folder", "Folder/Beta.md"), "Beta.md");
}

#[test]
fn relative_md_path_cross_folder() {
    assert_eq!(relative_md_path("A/B", "C/D.md"), "../../C/D.md");
}
