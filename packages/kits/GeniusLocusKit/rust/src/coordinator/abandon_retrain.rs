use super::*;

impl EstateCoordinator {
    pub(crate) fn abandon_retrain(&self, handle: &EstateHandle, span: DerivedRebuildSpanToken) {
        self.close_derived_rebuild_span(handle, span);
        self.retrain_entry_census_cursors.borrow_mut().remove(handle);
        self.basis_retrain_ended(handle);
    }
}
