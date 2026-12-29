//! `ObsidianAdapter`'s write path: notes and folder `index.md` files, leaving
//! withheld note paths untouched.

use crate::create_contained_parent::create_contained_parent;
use crate::error::VaultKitError;
use crate::key_by_name::key_by_name;
use crate::note_ir::NoteIR;
use crate::obsidian_adapter::{
    contained_vault_path, last_path_component, parent_folder, render, write_contained_file,
    ObsidianAdapter,
};
use crate::vault_adapter::{VaultAdapter, VaultProgress};
use crate::withholding_vault_adapter::WithholdingVaultAdapter;
use std::collections::{HashMap, HashSet};
use std::path::Path;

impl WithholdingVaultAdapter for ObsidianAdapter {
    /// A withheld note still passes the lexical path check, gets its folder
    /// created and checked, is resolvable by name, is listed in its folder's
    /// `index.md` and counts toward progress; only the file check and the
    /// write of its own file are skipped.
    ///
    /// Fires `progress(processed, total)` every 100 items and at the final item.
    fn from_ir_withholding(
        &self,
        notes: &[NoteIR],
        vault_path: &Path,
        progress: Option<&VaultProgress<'_>>,
        withholding: &HashSet<String>,
    ) -> Result<(), VaultKitError> {
        std::fs::create_dir_all(vault_path)?;
        let key_by_name = key_by_name(notes);
        // Folder → its notes, for index.md emission.
        let mut folder_notes: HashMap<String, Vec<&NoteIR>> = HashMap::new();

        let total = notes.len();
        for (index, note) in notes.iter().enumerate() {
            // The note is written at `<stable_source_key>.md`, so the folder
            // tree mirrors the wing/room path that `DrawerMapping` encoded
            // into the key on export. Re-reading recovers the same
            // `stable_source_key` and `original_path`.
            let relative = format!("{}.md", note.stable_source_key);
            // Containment gate — two layers, run for withheld notes too:
            // Layer 1 (lexical):  contained_vault_path rejects traversal
            //   components (.. / absolute / leading ~ / backslash / empty / . / ':') before touching the disk.
            // Layer 2 (symlink):  create_contained_parent checks the parent's
            //   deepest existing ancestor resolves inside the vault root before
            //   creating it, catching pre-existing symlinks in the vault tree.
            let file_path = contained_vault_path(vault_path, &relative)?;
            create_contained_parent(vault_path, &file_path)?;
            if !withholding.contains(&relative) {
                let text = render(note, self.pure_obsidian_links, &key_by_name);
                write_contained_file(&file_path, text.as_bytes())?;
            }
            folder_notes.entry(parent_folder(&note.stable_source_key)).or_default().push(note);

            let processed = index + 1;
            if let Some(cb) = progress {
                if processed % 100 == 0 || processed == total {
                    cb(processed, total);
                }
            }
        }
        write_folder_indexes(vault_path, &folder_notes, withholding)
    }

    fn as_vault_adapter(&self) -> &dyn VaultAdapter {
        self
    }
}

/// Emit one `index.md` per folder that contains notes, folders and their
/// entries in sorted order for deterministic output. An index whose
/// vault-relative path is in `withholding` (a held note keyed `<folder>/index`)
/// is not written, so the held file keeps its bytes; its folder is still
/// created and checked.
fn write_folder_indexes(
    vault_path: &Path,
    folder_notes: &HashMap<String, Vec<&NoteIR>>,
    withholding: &HashSet<String>,
) -> Result<(), VaultKitError> {
    let mut folders: Vec<&String> = folder_notes.keys().collect();
    folders.sort();
    for folder in folders {
        let mut child_notes: Vec<&NoteIR> = folder_notes[folder].clone();
        child_notes.sort_by(|a, b| a.stable_source_key.cmp(&b.stable_source_key));

        let mut index_content = String::from("# Index\n\n");
        for child in child_notes {
            let filename = last_path_component(&child.stable_source_key);
            // Link text is the filename; path is relative within the same folder.
            index_content.push_str(&format!("- [{filename}]({filename}.md)\n"));
        }

        // Same containment gate as note writes; the folder already exists, so
        // create_contained_parent canonicalizes it at once.
        let index_relative = if folder.is_empty() {
            "index.md".to_owned()
        } else {
            format!("{folder}/index.md")
        };
        let index_path = contained_vault_path(vault_path, &index_relative)?;
        create_contained_parent(vault_path, &index_path)?;
        if !withholding.contains(&index_relative) {
            write_contained_file(&index_path, index_content.as_bytes())?;
        }
    }
    Ok(())
}
