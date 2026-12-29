//! ObsidianAdapter::to_ir on real vault files: parsing, skipped indexes and logs, symlinks.

use vault_kit::{ObsidianAdapter, VaultAdapter, WikiLink};

use super::support::{temp_vault, write_note};

#[test]
fn parses_frontmatter_wikilinks_tags_and_folder() {
    let vault_guard = temp_vault();
    let vault = vault_guard.path();
    write_note(
        vault,
        "Area/Sub/Carbon.md",
        "---\nwing: wing_owner\nroom: research\ncreated: 2024-03-04T05:06:07.000Z\n---\nA note about [[Organic Chemistry]] and [[Q11173|benzene]].\nFiled under #chemistry and #reference.\n",
    );

    let adapter = ObsidianAdapter::new();
    let notes = adapter.to_ir(vault).unwrap();
    assert_eq!(notes.len(), 1);
    let note = &notes[0];
    assert_eq!(note.stable_source_key, "Area/Sub/Carbon");
    assert_eq!(note.original_path, "Area/Sub");
    assert_eq!(note.frontmatter.get("wing").map(String::as_str), Some("wing_owner"));
    assert_eq!(note.frontmatter.get("room").map(String::as_str), Some("research"));
    assert_eq!(
        note.origin_date.as_ref().map(|o| o.iso8601.as_str()),
        Some("2024-03-04T05:06:07.000Z")
    );
    assert_eq!(note.links.len(), 2);
    assert!(note.links.contains(&WikiLink::new(
        "Organic Chemistry",
        None,
        "Organic Chemistry"
    )));
    assert!(note.links.contains(&WikiLink::new(
        "Q11173",
        Some("benzene".to_owned()),
        "Q11173|benzene"
    )));
    assert_eq!(note.tags, vec!["chemistry", "reference"]);
}

#[test]
fn importer_skips_index_md() {
    let vault_guard = temp_vault();
    let vault = vault_guard.path();
    write_note(vault, "Folder/RealNote.md", "---\nroom: r\n---\nReal note body.");
    // Write an index.md that must be skipped on import.
    write_note(vault, "Folder/index.md", "# Index\n\n- [RealNote](RealNote.md)\n");

    let adapter = ObsidianAdapter::new();
    let notes = adapter.to_ir(vault).unwrap();
    assert_eq!(notes.len(), 1, "index.md must be skipped; only RealNote should import");
    assert_eq!(notes[0].stable_source_key, "Folder/RealNote");
}

#[test]
fn importer_skips_log_md() {
    let vault_guard = temp_vault();
    let vault = vault_guard.path();
    write_note(vault, "Real.md", "Real body.");
    write_note(vault, "log.md", "# Log\n\nSome log entry.");

    let adapter = ObsidianAdapter::new();
    let notes = adapter.to_ir(vault).unwrap();
    assert_eq!(notes.len(), 1, "log.md must be skipped");
    assert_eq!(notes[0].stable_source_key, "Real");
}

/// to_ir must skip a symlinked markdown file inside the vault — following it
/// could read content from outside the vault root.
#[cfg(unix)]
#[test]
fn to_ir_skips_symlinked_markdown_files() {
    let base_guard = temp_vault();
    let base = base_guard.path();
    let vault = base.join("vault");
    let outside = base.join("outside-secret.md");
    std::fs::create_dir_all(&vault).unwrap();
    std::fs::write(&outside, "EXFILTRATED_SECRET").unwrap();
    // Pre-plant a symlink inside the vault pointing to the file outside.
    std::os::unix::fs::symlink(&outside, vault.join("secret.md")).unwrap();
    write_note(&vault, "safe.md", "safe");

    let adapter = ObsidianAdapter::new();
    let notes = adapter.to_ir(&vault).unwrap();

    // Only the legitimate note must be returned; the symlinked file must be skipped.
    assert_eq!(notes.len(), 1, "symlinked .md file must be skipped");
    assert_eq!(notes[0].stable_source_key, "safe");
    assert_eq!(notes[0].flattened_body(), "safe");
}
