use crate::common::TempPath;
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use vault_kit::test_seams::from_ir_withholding;
use vault_kit::{Block, NoteIR, ObsidianAdapter, VaultKitError};

fn note(key: &str, body: &str) -> NoteIR {
    NoteIR::new(key, vec![Block::markdown(body.to_owned())], HashMap::new(), vec![], vec![], "", None, None)
}

fn held(paths: &[&str]) -> HashSet<String> {
    paths.iter().map(|p| (*p).to_owned()).collect()
}

#[test]
fn held_note_is_unwritten_but_its_folder_and_index_entry_remain() {
    let guard = TempPath::dir("vaultkit-withhold");
    let vault = guard.path();
    let notes = [note("Wing/Room/held", "held body"), note("Wing/Room/kept", "kept body")];

    from_ir_withholding(&ObsidianAdapter::new(), &notes, vault, None, &held(&["Wing/Room/held.md"]))
        .unwrap();

    assert!(!vault.join("Wing/Room/held.md").exists());
    assert!(vault.join("Wing/Room/kept.md").is_file());
    assert_eq!(
        std::fs::read_to_string(vault.join("Wing/Room/index.md")).unwrap(),
        "# Index\n\n- [held](held.md)\n- [kept](kept.md)\n",
    );
}

#[test]
fn fully_held_folder_is_still_created_with_its_index() {
    let guard = TempPath::dir("vaultkit-withhold");
    let vault = guard.path();

    from_ir_withholding(&ObsidianAdapter::new(), &[note("Only/held", "x")], vault, None, &held(&["Only/held.md"]))
        .unwrap();

    assert!(vault.join("Only").is_dir());
    assert!(!vault.join("Only/held.md").exists());
    assert_eq!(
        std::fs::read_to_string(vault.join("Only/index.md")).unwrap(),
        "# Index\n\n- [held](held.md)\n",
    );
}

#[test]
fn progress_counts_held_notes() {
    let guard = TempPath::dir("vaultkit-withhold");
    let calls = Mutex::new(Vec::new());
    let progress = |done: usize, total: usize| calls.lock().unwrap().push((done, total));
    let notes = [note("a", "a"), note("b", "b")];

    from_ir_withholding(&ObsidianAdapter::new(), &notes, guard.path(), Some(&progress), &held(&["b.md"]))
        .unwrap();

    assert_eq!(*calls.lock().unwrap(), vec![(2, 2)]);
}

#[cfg(unix)]
#[test]
fn symlink_at_held_path_is_left_alone() {
    let guard = TempPath::dir("vaultkit-withhold");
    let vault = guard.path().join("vault");
    let outside = guard.path().join("outside.md");
    std::fs::create_dir_all(&vault).unwrap();
    std::fs::write(&outside, "outside").unwrap();
    std::os::unix::fs::symlink(&outside, vault.join("held.md")).unwrap();

    from_ir_withholding(&ObsidianAdapter::new(), &[note("held", "changed")], &vault, None, &held(&["held.md"]))
        .unwrap();

    assert_eq!(std::fs::read_to_string(&outside).unwrap(), "outside");
    let link = vault.join("held.md");
    assert!(std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
    assert_eq!(std::fs::read_link(&link).unwrap(), outside);
}

#[test]
fn held_note_at_folder_index_path_keeps_its_bytes() {
    let guard = TempPath::dir("vaultkit-withhold");
    let vault = guard.path();
    std::fs::create_dir_all(vault.join("Wing")).unwrap();
    std::fs::write(vault.join("Wing/index.md"), "user's own index note").unwrap();
    let notes = [note("Wing/index", "rendered"), note("Wing/kept", "kept body"), note("Other/note", "other")];

    from_ir_withholding(&ObsidianAdapter::new(), &notes, vault, None, &held(&["Wing/index.md"])).unwrap();

    assert_eq!(std::fs::read_to_string(vault.join("Wing/index.md")).unwrap(), "user's own index note");
    assert!(vault.join("Wing/kept.md").is_file());
    assert_eq!(
        std::fs::read_to_string(vault.join("Other/index.md")).unwrap(),
        "# Index\n\n- [note](note.md)\n",
    );
}

#[test]
fn traversal_in_held_key_is_still_refused() {
    let guard = TempPath::dir("vaultkit-withhold");

    let result = from_ir_withholding(&ObsidianAdapter::new(), &[note("../escape", "x")], guard.path(), None, &held(&["../escape.md"]));

    assert!(matches!(result, Err(VaultKitError::AdapterError(_))));
}
