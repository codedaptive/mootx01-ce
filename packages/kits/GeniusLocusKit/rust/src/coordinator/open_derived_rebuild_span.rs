//! `EstateCoordinator::open_derived_rebuild_span`: Open a derived-rebuild span (the reindex and
//! import-tail backfills, the import-tail fact pass, the basis retrain).

use super::*;

impl EstateCoordinator {
    /// Open a derived-rebuild span (the reindex and import-tail backfills,
    /// the import-tail fact pass, the basis retrain). Returns the token its
    /// close must present: it carries the estate's span generation, assigned
    /// when the estate opens and dropped by `close`, so every span opened
    /// during one open of the estate carries the same generation and a span
    /// opened after a reopen carries a new one. On a handle that is not open
    /// (a run that reached here after `close`) no span opens and no
    /// generation is created: the token carries generation 0, which no open
    /// assigns, so no later close can match it.
    pub fn open_derived_rebuild_span(&self, handle: &EstateHandle) -> DerivedRebuildSpanToken {
        let Some(generation) = self.derived_rebuild_generations.borrow().get(handle).copied() else {
            return DerivedRebuildSpanToken { generation: 0 };
        };
        *self.derived_rebuild_depth.borrow_mut().entry(*handle).or_insert(0) += 1;
        DerivedRebuildSpanToken { generation }
    }
}
