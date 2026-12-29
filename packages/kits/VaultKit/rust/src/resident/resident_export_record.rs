//! `ResidentExportRecord`: the notes one resident export rendered, their
//! lineages' row ids, the paths it skipped, and whether its vault write
//! returned.

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, MutexGuard, PoisonError};

use uuid::Uuid;

use super::resident_exported_note::ResidentExportedNote;

#[derive(Default)]
struct State {
    notes: Vec<ResidentExportedNote>,
    drawer_id_by_lineage: HashMap<Uuid, String>,
    skipped: HashSet<String>,
    written: bool,
}

/// The notes one resident export rendered, the projection's row id for each
/// exported lineage, the note paths it skipped because their file changed
/// since the service read it, and whether the whole vault write returned. Shared by the
/// export adapter and the service for one export call, made at the export's
/// instant (`stamped_at`, epoch milliseconds), the time of its manifest
/// pre-clear.
#[derive(Default)]
pub(super) struct ResidentExportRecord {
    stamped_at: i64,
    state: Mutex<State>,
}

impl ResidentExportRecord {
    /// An empty record for an export at `stamped_at`.
    pub(super) fn at(stamped_at: i64) -> Self {
        Self { stamped_at, state: Mutex::default() }
    }

    /// The export's instant, in epoch milliseconds.
    pub(super) fn stamped_at(&self) -> i64 {
        self.stamped_at
    }

    /// Keep the projection's row id for each exported lineage, which its stamp names.
    pub(super) fn projected(&self, drawer_id_by_lineage: HashMap<Uuid, String>) {
        self.lock().drawer_id_by_lineage = drawer_id_by_lineage;
    }

    /// Add `paths` to the note paths this export skipped.
    pub(super) fn skip(&self, paths: HashSet<String>) {
        self.lock().skipped.extend(paths);
    }

    /// Keep the notes rendered for this export, before any of them is written.
    pub(super) fn rendered(&self, notes: Vec<ResidentExportedNote>) {
        self.lock().notes = notes;
    }

    /// Mark the whole vault write, every note and folder index, as returned.
    pub(super) fn mark_written(&self) {
        self.lock().written = true;
    }

    /// The rendered notes, and whether the whole vault write returned.
    pub(super) fn snapshot(&self) -> (Vec<ResidentExportedNote>, bool) {
        let state = self.lock();
        (state.notes.clone(), state.written)
    }

    /// The note paths this export skipped.
    pub(super) fn skipped(&self) -> HashSet<String> {
        self.lock().skipped.clone()
    }

    /// The row id the projection named for `lineage`, if any.
    pub(super) fn drawer_id(&self, lineage: Uuid) -> Option<String> {
        self.lock().drawer_id_by_lineage.get(&lineage).cloned()
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
