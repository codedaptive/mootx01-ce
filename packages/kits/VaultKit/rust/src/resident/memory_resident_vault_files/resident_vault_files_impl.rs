//! The `ResidentVaultFiles` impl for `MemoryResidentVaultFiles`.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::time::SystemTime;

use super::MemoryResidentVaultFiles;
use crate::error::VaultKitError;
use crate::key_by_name::key_by_name;
use crate::note_from_markdown::note_from_markdown;
use crate::note_ir::NoteIR;
use crate::obsidian_adapter::{contained_vault_path, render};
use crate::resident::resident_vault_files::ResidentVaultFiles;
use crate::vault_adapter::VaultProgress;
use crate::vault_export_manifest::VaultExportManifest;
use crate::vault_export_manifest_entry::VaultExportManifestEntry;

fn visible_markdown(path: &str) -> bool {
    !path.starts_with('/') && path.ends_with(".md")
        && !path.split('/').any(|segment| segment.starts_with('.'))
}

impl ResidentVaultFiles for MemoryResidentVaultFiles {
    fn vault_path(&self) -> &Path { &self.root }
    fn is_directory(&self) -> bool { self.root_exists }

    fn markdown_modification_times(&self) -> HashMap<String, Option<SystemTime>> {
        self.state.lock().unwrap().files.iter()
            .filter(|(path, _)| visible_markdown(path))
            .map(|(path, (_, time))| (path.clone(), *time)).collect()
    }

    fn notes(&self, including: Option<&HashSet<String>>) -> Result<Vec<NoteIR>, VaultKitError> {
        let mut paths: Vec<_> = self.markdown_modification_times().into_keys().collect();
        paths.sort();
        let mut notes = Vec::new();
        for path in paths {
            let name = path.rsplit('/').next().unwrap();
            if name == "index.md" || name == "log.md" || including.is_some_and(|set| !set.contains(&path)) {
                continue;
            }
            notes.push(note_from_markdown(&path, &self.text(&path)?));
        }
        notes.sort_by(|a, b| a.stable_source_key.cmp(&b.stable_source_key));
        Ok(notes)
    }

    fn text(&self, relative: &str) -> Result<String, VaultKitError> {
        contained_vault_path(&self.root, relative)?;
        let state = self.state.lock().unwrap();
        if state.unreadable.contains(relative) {
            return Err(VaultKitError::Io(std::io::Error::from(std::io::ErrorKind::PermissionDenied)));
        }
        state.files.get(relative).map(|file| file.0.clone()).ok_or_else(||
            VaultKitError::Io(std::io::Error::from(std::io::ErrorKind::NotFound)))
    }

    fn write(&self, notes: &[NoteIR], progress: Option<&VaultProgress<'_>>, withholding: &HashSet<String>) -> Result<(), VaultKitError> {
        let keys = key_by_name(notes);
        let mut folders: BTreeMap<&str, Vec<&NoteIR>> = BTreeMap::new();
        for (offset, note) in notes.iter().enumerate() {
            let path = format!("{}.md", note.stable_source_key);
            contained_vault_path(&self.root, &path)?;
            if !withholding.contains(&path) { self.write_file(&path, &render(note, false, &keys))?; }
            let folder = note.stable_source_key.rsplit_once('/').map_or("", |(parent, _)| parent);
            folders.entry(folder).or_default().push(note);
            let processed = offset + 1;
            if processed % 100 == 0 || processed == notes.len() {
                if let Some(callback) = progress { callback(processed, notes.len()); }
            }
        }
        for (folder, mut children) in folders {
            children.sort_by(|a, b| a.stable_source_key.cmp(&b.stable_source_key));
            let mut content = String::from("# Index\n\n");
            for child in children {
                let name = child.stable_source_key.rsplit('/').next().unwrap();
                content.push_str(&format!("- [{name}]({name}.md)\n"));
            }
            let path = if folder.is_empty() { "index.md".to_owned() } else { format!("{folder}/index.md") };
            contained_vault_path(&self.root, &path)?;
            if withholding.contains(&path) {
                continue;
            }
            self.write_file(&path, &content)?;
        }
        Ok(())
    }

    fn read_manifest(&self) -> Result<Option<VaultExportManifest>, VaultKitError> {
        self.manifest_bytes().map(|bytes| VaultExportManifest::decode(&bytes)).transpose()
    }

    fn merge_manifest(&self, stamps: &BTreeMap<String, VaultExportManifestEntry>, stamped_at_epoch_seconds: i64) -> Result<(), VaultKitError> {
        let mut state = self.state.lock().unwrap();
        let merged = VaultExportManifest::merge_base(state.manifest.as_deref())?.merging(stamps, stamped_at_epoch_seconds);
        state.manifest = Some(merged.encoded());
        Ok(())
    }
}
