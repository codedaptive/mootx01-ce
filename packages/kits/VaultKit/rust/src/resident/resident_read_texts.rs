//! `ResidentReadTexts`: the text the service last read or wrote at each vault
//! path, which an export rechecks a note's file against before replacing it.

use std::collections::{HashMap, HashSet};

use super::resident_vault_files::ResidentVaultFiles;

/// The exact text the service last read at each vault-relative path (an
/// import's survivor reread) or wrote there (an export's agreed note), and the
/// paths an export skipped because their file changed after that read. A
/// skipped path is decided by the next import that reads it, which settles it.
#[derive(Clone, Default, Debug)]
pub(super) struct ResidentReadTexts {
    texts: HashMap<String, String>,
    skipped: HashSet<String>,
}

impl ResidentReadTexts {
    /// Keep each path's text as read, replacing any earlier text at it.
    pub(super) fn record_reads(&mut self, texts: &HashMap<String, String>) {
        self.texts.extend(texts.iter().map(|(path, text)| (path.clone(), text.clone())));
    }

    /// Keep `text` as the text an export wrote at `path`.
    pub(super) fn wrote(&mut self, path: String, text: String) {
        self.texts.insert(path, text);
    }

    /// Mark `paths` as skipped by an export.
    pub(super) fn skip(&mut self, paths: impl IntoIterator<Item = String>) {
        self.skipped.extend(paths);
    }

    /// Unmark `paths`: an import read them since the export skipped them.
    pub(super) fn settle<'a>(&mut self, paths: impl IntoIterator<Item = &'a String>) {
        for path in paths {
            self.skipped.remove(path);
        }
    }

    /// True when an export skipped `path` and no import has settled it.
    pub(super) fn is_skipped(&self, path: &str) -> bool {
        self.skipped.contains(path)
    }

    /// Drop `path`'s text and skip, as for a deleted note.
    pub(super) fn forget(&mut self, path: &str) {
        self.texts.remove(path);
        self.skipped.remove(path);
    }

    /// Drop every text and skip.
    pub(super) fn clear(&mut self) {
        self.texts.clear();
        self.skipped.clear();
    }

    /// The `paths` whose file reads and whose text differs from the text kept
    /// for them, or that have no kept text. A missing or unreadable file is
    /// unchanged: the export writes it again, and a deletion is only reported.
    pub(super) fn changed_since_read<'a>(
        &self,
        paths: impl IntoIterator<Item = &'a String>,
        files: &dyn ResidentVaultFiles,
    ) -> HashSet<String> {
        paths
            .into_iter()
            .filter(|path| files.text(path).is_ok_and(|text| Some(&text) != self.texts.get(*path)))
            .cloned()
            .collect()
    }
}
