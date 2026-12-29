//! `ImportPlan`: what one import cycle's per-note decisions came to.

use std::collections::{BTreeMap, HashMap};

use super::resident_manifest_stamps::ResidentManifestStamps;
use crate::canonical_batch::canonical_batch;
use crate::note_ir::NoteIR;

/// What `plan_imports` decided for one import cycle.
#[derive(Default)]
pub(super) struct ImportPlan {
    /// The notes to import, in survivor order.
    pub(super) imports: Vec<NoteIR>,
    /// True when a double change may be written back through the export
    /// privacy fence.
    pub(super) write_back: bool,
    /// The stamps of the baselines the plan set (double changes).
    pub(super) stamps: ResidentManifestStamps,
    /// Paths imported at a restart with no usable stamp, recorded once the
    /// import returns (S-545).
    pub(super) stampless_paths: Vec<String>,
}

impl ImportPlan {
    /// Each import's vault-relative path to its text in `texts` (looked up by
    /// that path's own bytes), the texts the import's manifest pre-clear
    /// hashes. The imports are one batch in survivor order (`canonical_batch`):
    /// canonically equivalent paths are one entry, under the first path,
    /// holding the last text.
    pub(super) fn import_texts(&self, texts: &HashMap<String, String>) -> BTreeMap<String, String> {
        canonical_batch(self.imports.iter().filter_map(|note| {
            let path = format!("{}.md", note.stable_source_key);
            let text = texts.get(&path)?.clone();
            Some((path, text))
        }))
    }
}
