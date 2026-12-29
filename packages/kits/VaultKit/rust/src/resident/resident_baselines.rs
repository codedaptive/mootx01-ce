//! `ResidentBaselines`: each lineage's agreed state, and the last text at paths
//! an export moved a lineage away from.

use super::synced_note::SyncedNote;
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

/// The resident sync's baselines.
#[derive(Debug, Clone, Default)]
pub struct ResidentBaselines {
    synced: HashMap<Uuid, SyncedNote>,
    /// Vault text at a previously synced path an export moved the lineage away
    /// from, so the same old-file text does not record its stale-path conflict
    /// again.
    stale_path_texts: HashMap<String, String>,
}

impl ResidentBaselines {
    /// The agreed state of `lineage`, if it has one.
    pub fn synced(&self, lineage: Uuid) -> Option<&SyncedNote> {
        self.synced.get(&lineage)
    }

    /// Record a lineage's agreed state. Only an export moves a lineage to
    /// another path; the old path then keeps its last agreed text, so the
    /// unchanged old file is no conflict and an edit there is a stale-path
    /// conflict. The new path is no longer stale.
    pub fn set_baseline(&mut self, synced: SyncedNote, lineage: Uuid) {
        if let Some(previous) = self.synced.get(&lineage).filter(|previous| previous.vault_path != synced.vault_path) {
            self.stale_path_texts.insert(previous.vault_path.clone(), previous.vault_text.clone());
        }
        self.stale_path_texts.remove(&synced.vault_path);
        self.synced.insert(lineage, synced);
    }

    /// The last recorded text at a stale path, if `path` is one.
    pub fn stale_text(&self, path: &str) -> Option<&str> {
        self.stale_path_texts.get(path).map(String::as_str)
    }

    /// Record `text` as the last text seen at the stale `path`.
    pub fn record_stale_text(&mut self, path: impl Into<String>, text: impl Into<String>) {
        self.stale_path_texts.insert(path.into(), text.into());
    }

    /// Forget the stale text at `path`; baselines are kept.
    pub fn forget_path(&mut self, path: &str) {
        self.stale_path_texts.remove(path);
    }

    /// Drop every baseline and every stale text.
    pub fn clear(&mut self) {
        self.synced.clear();
        self.stale_path_texts.clear();
    }

    /// The lineage among `lineages` to check a note at `path` against: the one
    /// synced at `path`, else the first synced one, such as the moot_id after a
    /// human rename or copy; `None` when none is synced.
    ///
    /// Candidates are taken in ascending `Uuid` order, which equals Swift's sort
    /// by uppercase `uuidString`: the hex digits and hyphen positions agree.
    pub fn lineage_for(&self, lineages: &HashSet<Uuid>, path: &str) -> Option<Uuid> {
        let mut sorted: Vec<Uuid> = lineages.iter().copied().collect();
        sorted.sort();
        let synced_at = |lineage: &Uuid| self.synced.get(lineage).map(|synced| synced.vault_path.as_str());
        sorted
            .iter()
            .find(|lineage| synced_at(lineage) == Some(path))
            .or_else(|| sorted.iter().find(|lineage| synced_at(lineage).is_some()))
            .copied()
    }
}
