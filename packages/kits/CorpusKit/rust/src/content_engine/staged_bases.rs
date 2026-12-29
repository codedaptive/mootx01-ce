// staged_bases.rs: what a staged training pass hands the reindex publish (the
// pass behind `reindex`, the budgeted reindex and the young-basis settle), and
// the install and restore of the serving providers it records.

use super::*;

/// What a staged training pass hands the reindex publish: the trained basis
/// rows to commit with the generation, and each slot's displaced serving
/// provider and digest, in install order, for the restore.
#[derive(Default)]
pub(super) struct StagedBases {
    pub(super) rows: Vec<PersistedBasis>,
    displaced: Vec<(usize, crate::corpus::ProviderHandle, String)>,
}

impl CorpusContentEngine {
    /// Installs `provider` and `digest` as slot `index`'s serving basis. With
    /// `staged`, `row` is staged for the publish and the displaced provider and
    /// digest are kept for the restore; without it, `row` was already committed.
    pub(super) fn install_trained_basis(
        &self,
        index: usize,
        provider: Box<dyn TrainableEmbeddingBasis>,
        digest: String,
        row: PersistedBasis,
        staged: Option<&mut StagedBases>,
    ) {
        let slot = &self.slots[index];
        let handle = crate::corpus::ProviderHandle::Trainable(provider);
        let displaced_handle = std::mem::replace(
            &mut *slot.handle.lock().unwrap_or_else(|p| p.into_inner()), handle);
        let displaced_digest = std::mem::replace(
            &mut *slot.basis_digest.lock().unwrap_or_else(|p| p.into_inner()), digest);
        if let Some(staged) = staged {
            staged.rows.push(row);
            staged.displaced.push((index, displaced_handle, displaced_digest));
        }
    }

    /// Puts every displaced serving provider and digest back, newest first,
    /// so a slot installed twice ends on the provider it served before the pass.
    pub(super) fn restore_displaced_bases(&self, staged: StagedBases) {
        for (index, handle, digest) in staged.displaced.into_iter().rev() {
            let slot = &self.slots[index];
            *slot.handle.lock().unwrap_or_else(|p| p.into_inner()) = handle;
            *slot.basis_digest.lock().unwrap_or_else(|p| p.into_inner()) = digest;
        }
    }
}
