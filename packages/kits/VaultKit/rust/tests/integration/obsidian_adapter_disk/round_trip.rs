//! ObsidianAdapter round trips through real vault directories, in both link modes.

use vault_kit::{ObsidianAdapter, VaultAdapter};

use super::support::{temp_vault, write_note};

#[test]
fn round_trip_is_stable_pure_obsidian_mode() {
    // Pure-Obsidian mode: wikilinks in body are preserved byte-for-byte.
    let source_guard = temp_vault();
    let source = source_guard.path();
    let dest_guard = temp_vault();
    let dest = dest_guard.path();

    write_note(
        source,
        "Folder/Alpha.md",
        "---\nroom: inbox\nudc: 004\n---\nBody with a [[Link]] and a #topic tag.\nSecond line.\n",
    );
    write_note(source, "Beta.md", "---\nroom: archive\n---\nPlain note, no links.\n");

    let adapter = ObsidianAdapter::with_options(true); // pure-Obsidian mode
    let first = adapter.to_ir(source).unwrap();
    adapter.from_ir(&first, dest).unwrap();
    let second = adapter.to_ir(dest).unwrap();

    // Core fields must be equal.
    assert_eq!(first.len(), second.len());
    for (a, b) in first.iter().zip(second.iter()) {
        assert_eq!(a.stable_source_key, b.stable_source_key);
        assert_eq!(a.body, b.body);
        assert_eq!(a.tags, b.tags);
    }
}

#[test]
fn round_trip_is_stable_default_okf_mode() {
    // OKF default mode: link targets survive the round-trip.
    let source_guard = temp_vault();
    let source = source_guard.path();
    let dest_guard = temp_vault();
    let dest = dest_guard.path();

    write_note(
        source,
        "Folder/Alpha.md",
        "---\nroom: inbox\nudc: 004\n---\nBody with a [[Link]] and a #topic tag.\nSecond line.\n",
    );
    write_note(source, "Beta.md", "---\nroom: archive\n---\nPlain note, no links.\n");

    let adapter = ObsidianAdapter::new(); // OKF default
    let first = adapter.to_ir(source).unwrap();
    adapter.from_ir(&first, dest).unwrap();
    let second = adapter.to_ir(dest).unwrap();

    assert_eq!(first.len(), second.len());
    for (a, b) in first.iter().zip(second.iter()) {
        assert_eq!(a.stable_source_key, b.stable_source_key);
        assert_eq!(a.tags, b.tags);
        // Link targets survive (raw encoding may change wiki→standard-md).
        let a_targets: std::collections::HashSet<_> =
            a.links.iter().map(|l| &l.target).collect();
        let b_targets: std::collections::HashSet<_> =
            b.links.iter().map(|l| &l.target).collect();
        assert_eq!(a_targets, b_targets, "link targets must survive OKF round-trip");
    }
}
