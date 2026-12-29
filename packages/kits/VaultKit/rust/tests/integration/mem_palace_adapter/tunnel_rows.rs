//! Tunnels in `tunnels.json` map to notes with one wikilink each.

use super::support::{fixture_notes, fm, note};
use vault_kit::{Block, WikiLink};

// MARK: - Store 2: tunnels

#[test]
fn labeled_tunnel_wikilink_to_target_endpoints_in_frontmatter() {
    let notes = fixture_notes();
    let n = note("aaaa000011112222", &notes);
    assert_eq!(n.kind, "tunnel");
    assert_eq!(n.body, vec![Block::markdown("Decision informs diary handoff")]);
    assert_eq!(
        n.links,
        vec![WikiLink::new("fulcrum/diary", None, "Decision informs diary handoff")]
    );
    assert_eq!(
        n.frontmatter,
        fm(&[
            ("source_wing", "mootx01"),
            ("source_room", "decisions"),
            ("target_wing", "fulcrum"),
            ("target_room", "diary"),
            ("created_at", "2026-05-29T08:38:47.205501+00:00"),
        ])
    );
    assert_eq!(n.path_components, vec!["mootx01", "decisions"]);
    assert_eq!(n.original_path, "mootx01/decisions");
    // "+00:00" offset stripped, microseconds truncated.
    assert_eq!(
        n.origin_date.as_ref().map(|d| d.iso8601.as_str()),
        Some("2026-05-29T08:38:47.205Z")
    );
}

#[test]
fn unlabeled_tunnel_endpoint_fallback_keeps_body_and_link_non_empty() {
    let notes = fixture_notes();
    let n = note("bbbb000011112222", &notes);
    assert_eq!(n.body, vec![Block::markdown("fulcrum/diary -> mootx01/storage")]);
    assert_eq!(
        n.links,
        vec![WikiLink::new("mootx01/storage", None, "fulcrum/diary -> mootx01/storage")]
    );
    assert!(!n.frontmatter.contains_key("created_at"));
    assert!(n.origin_date.is_none());
}
