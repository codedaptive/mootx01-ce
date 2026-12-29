//! Vault note-hash checks that write real files to a scratch vault.

use crate::scratch::ScratchDir;

/// A unique scratch directory for one vault test; the guard removes it when dropped.
fn temp_vault_dir() -> (ScratchDir, std::path::PathBuf) {
    let scratch = ScratchDir::new("aria-rust-vault-test");
    let dir = scratch.path().to_path_buf();
    (scratch, dir)
}

#[test]
fn hash_all_notes_skips_directory_named_md() {
    // A directory named "directory.md" inside a vault is not a note.
    // `collect_and_hash` checks `file_type.is_dir()` first and recurses
    // into directories rather than hashing them. A `directory.md` folder
    // is entered (which is fine — its contents are enumerable), but the
    // directory itself is never added to the output map.
    // This test ensures no panic and no spurious hash entry for the directory.
    use aria_mcp::vault_tools::hash_all_notes;

    let (_scratch, vault) = temp_vault_dir();

    // Create a sub-directory named "directory.md" — not a regular file.
    let dir_md = vault.join("directory.md");
    std::fs::create_dir_all(&dir_md).expect("create directory.md sub-dir");

    // Also add a real note alongside the directory.
    std::fs::write(vault.join("real_note.md"), b"# Real note\n\nContent.")
        .expect("write real_note.md");

    let hashes = hash_all_notes(&vault)
        .expect("hash_all_notes must not throw for a vault containing directory.md");

    // Only the real note should appear; the directory.md entry must be absent.
    assert_eq!(
        hashes.len(),
        1,
        "Expected 1 hash entry (real_note.md only); directory.md must be skipped. Got: {:?}",
        hashes.keys().collect::<Vec<_>>()
    );
    assert!(
        hashes.contains_key("real_note.md"),
        "real_note.md must appear in the hash map"
    );
}

#[test]
fn hash_all_notes_skips_okf_navigation_stem_all_md() {
    use aria_mcp::vault_tools::hash_all_notes;

    let (_scratch, vault) = temp_vault_dir();
    std::fs::create_dir(vault.join("sub")).expect("create subdirectory");
    for name in [
        "index.md.md",
        "log.md.md",
        "notes.md.md",
        "real_note.md",
        "sub/index.md.md",
    ] {
        std::fs::write(vault.join(name), b"note").expect("write note");
    }

    let hashes = hash_all_notes(&vault).expect("hash vault notes");
    assert_eq!(
        hashes.keys().map(String::as_str).collect::<Vec<_>>(),
        ["notes.md.md", "real_note.md"]
    );
}
