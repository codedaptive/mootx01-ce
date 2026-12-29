//! ObsidianAdapter::from_ir to real vault directories: folder indexes, OKF keys, symlinks.

use vault_kit::{ObsidianAdapter, VaultAdapter};

use super::support::{temp_vault, write_note};

#[test]
fn from_ir_emits_index_md_per_folder() {
    let source_guard = temp_vault();
    let source = source_guard.path();
    let dest_guard = temp_vault();
    let dest = dest_guard.path();

    write_note(source, "Folder/NoteA.md", "---\nroom: a\n---\nNote A.");
    write_note(source, "Folder/NoteB.md", "---\nroom: b\n---\nNote B.");
    write_note(source, "Root.md", "---\nroom: r\n---\nRoot note.");

    let adapter = ObsidianAdapter::new();
    let notes = adapter.to_ir(source).unwrap();
    adapter.from_ir(&notes, dest).unwrap();

    // Root index.md must exist.
    assert!(dest.join("index.md").exists(), "root index.md must be emitted");

    // Folder/index.md must exist and list NoteA and NoteB.
    let folder_index = dest.join("Folder").join("index.md");
    assert!(folder_index.exists(), "Folder/index.md must be emitted");
    let content = std::fs::read_to_string(&folder_index).unwrap();
    assert!(content.contains("[NoteA](NoteA.md)"), "folder index must link NoteA");
    assert!(content.contains("[NoteB](NoteB.md)"), "folder index must link NoteB");
}

#[test]
fn okf_validity_every_note_has_type_key() {
    let source_guard = temp_vault();
    let source = source_guard.path();
    let dest_guard = temp_vault();
    let dest = dest_guard.path();

    write_note(source, "Alpha.md", "---\nroom: a\n---\nAlpha body.");
    write_note(source, "Folder/Beta.md", "---\nroom: b\n---\nBeta body.");

    let adapter = ObsidianAdapter::new();
    let notes = adapter.to_ir(source).unwrap();
    adapter.from_ir(&notes, dest).unwrap();

    // Every .md file that is NOT an index must carry type:.
    let mut checked = 0;
    let mut stack = vec![dest.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().map(|e| e == "md").unwrap_or(false) {
                let stem = path.file_stem().unwrap().to_string_lossy();
                if stem == "index" || stem == "log" { continue; }
                let content = std::fs::read_to_string(&path).unwrap();
                assert!(content.contains("type:"), "every note must have type: OKF key — failed for {path:?}");
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 2, "expected exactly 2 note files");
}

// MARK: - Symlink boundary hardening

/// from_ir must refuse to write to a path that is already a symlink —
/// write_contained_file guards this via symlink_metadata before fs::write.
#[cfg(unix)]
#[test]
fn from_ir_rejects_pre_existing_symlinked_output_file() {
    let base_guard = temp_vault();
    let base = base_guard.path();
    let vault = base.join("vault");
    let outside = base.join("outside.md");
    std::fs::create_dir_all(&vault).unwrap();
    std::fs::write(&outside, "original-outside-content").unwrap();
    // Pre-plant the symlink at the exact export target path.
    std::os::unix::fs::symlink(&outside, vault.join("note.md")).unwrap();

    let adapter = ObsidianAdapter::new();
    let result = adapter.from_ir(
        &[vault_kit::NoteIR::with_moot_id(
            "note".to_owned(),
            vec![vault_kit::Block::markdown("changed".to_owned())],
            std::collections::HashMap::new(),
            vec![],
            vec![],
            "".to_owned(),
            None,
            None,
            None,
        )],
        &vault,
    );

    // The write must fail because a symlink exists at the target path.
    assert!(result.is_err(), "from_ir must reject a pre-existing symlinked output path");
    // The file outside the vault must be untouched.
    let content = std::fs::read_to_string(&outside).unwrap();
    assert_eq!(content, "original-outside-content", "outside file must not be modified");
}

/// from_ir must succeed for a normal (non-symlink) export to a clean vault.
#[test]
fn from_ir_accepts_legitimate_non_symlink_export() {
    let vault_guard = temp_vault();
    let vault = vault_guard.path();

    let adapter = ObsidianAdapter::new();
    adapter
        .from_ir(
            &[vault_kit::NoteIR::with_moot_id(
                "Wing/Room/note".to_owned(),
                vec![vault_kit::Block::markdown("hello".to_owned())],
                std::collections::HashMap::new(),
                vec![],
                vec![],
                "Wing/Room".to_owned(),
                None,
                None,
                None,
            )],
            vault,
        )
        .unwrap();

    let expected = vault.join("Wing/Room/note.md");
    assert!(expected.exists(), "legitimate export must create the note file inside the vault");
    let content = std::fs::read_to_string(&expected).unwrap();
    assert!(content.contains("hello"), "exported note must contain the body text");
}
