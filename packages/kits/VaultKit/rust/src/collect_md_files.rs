//! `collect_md_files`: `ObsidianAdapter`'s import walk, the vault's `.md` notes
//! read into `NoteIR`s.

use crate::error::VaultKitError;
use crate::list_vault_dir::list_vault_dir;
use crate::note_from_markdown::note_from_markdown;
use crate::note_ir::NoteIR;
use crate::open_vault_component::open_vault_component;
use crate::open_vault_root::open_vault_root;
use crate::read_vault_walk_entry::read_vault_walk_entry;
use crate::vault_component::VaultComponent;
use crate::vault_component_kind::VaultComponentKind;
use crate::vault_dir::VaultDir;
use std::collections::HashSet;
use std::path::Path;

// MARK: - Filesystem traversal

/// Recursively collect `.md` files under `dir`, skipping hidden files and
/// folders (those whose name starts with `.`), links, entries that are
/// neither folders nor regular files, and OKF nav files (those whose stem,
/// after stripping every trailing `.md`, is `index` or `log`: `index.md`,
/// `log.md`, `index.md.md`). `before_read` is called with each selected note's full path
/// (`vault_root` joined with its vault-relative key) immediately before it is
/// read.
///
/// `dir` is opened as the root (links in its own path are followed; a
/// failure is `VaultKitError::Io`). Below it every folder and note is opened
/// relative to its open parent folder and never through a link, so a folder
/// swapped for a link after it was listed is skipped, and one swapped after
/// it was opened is still read from the folder that was opened.
pub(crate) fn collect_md_files(
    dir: &Path,
    vault_root: &Path,
    out: &mut Vec<NoteIR>,
    including: Option<&HashSet<String>>,
    before_read: &mut dyn FnMut(&Path),
) -> Result<(), VaultKitError> {
    let root = open_vault_root(dir).map_err(VaultKitError::Io)?;
    let mut walk = Walk { vault_root, out, including, before_read };
    walk.folder(&root, "")
}

struct Walk<'a> {
    vault_root: &'a Path,
    out: &'a mut Vec<NoteIR>,
    including: Option<&'a HashSet<String>>,
    before_read: &'a mut dyn FnMut(&Path),
}

impl Walk<'_> {
    /// Walks the open folder `dir`, whose vault-relative key is `prefix`
    /// (empty for the root).
    fn folder(&mut self, dir: &VaultDir, prefix: &str) -> Result<(), VaultKitError> {
        for (file_name, kind) in list_vault_dir(dir).map_err(VaultKitError::Io)? {
            let name = file_name.to_string_lossy();
            if name.starts_with('.') {
                continue;
            }
            let relative = if prefix.is_empty() { name.into_owned() } else { format!("{prefix}/{name}") };
            match kind {
                Some(VaultComponentKind::Folder) => {
                    let opened = open_vault_component(dir, &file_name, VaultComponentKind::Folder);
                    if let VaultComponent::Folder(child) = opened.map_err(VaultKitError::Io)? {
                        self.folder(&child, &relative)?;
                    }
                }
                Some(VaultComponentKind::File) => self.note(dir, &file_name, relative)?,
                None => {}
            }
        }
        Ok(())
    }

    /// Reads the selected `.md` note `file_name` under `dir`, keyed `relative`.
    fn note(&mut self, dir: &VaultDir, file_name: &std::ffi::OsStr, relative: String) -> Result<(), VaultKitError> {
        let name = file_name.to_string_lossy();
        if !name.ends_with(".md") {
            return Ok(());
        }
        // Skip OKF navigation files: index.md (which from_ir emits for OKF
        // progressive disclosure) and log.md are not notes, nor is any name
        // whose stem, after stripping every trailing `.md`, is index or log.
        let stem = name.trim_end_matches(".md");
        if stem == "index" || stem == "log" {
            return Ok(());
        }
        // Selection gate — placed before the read so an unselected note costs
        // a directory entry, not a file read plus a full parse.
        if self.including.is_some_and(|selected| !selected.contains(&relative)) {
            return Ok(());
        }
        (self.before_read)(&self.vault_root.join(&relative));
        if let Some(raw) = read_vault_walk_entry(dir, file_name)? {
            self.out.push(note_from_markdown(&relative, &raw));
        }
        Ok(())
    }
}
