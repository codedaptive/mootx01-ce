use crate::coordinator::EstateCoordinator;

impl EstateCoordinator {
    /// Test seam: sets the hook the next `enqueue_missing_drawers` that has
    /// drawers to queue runs once, after its sweep and before its first pass.
    /// The hook is taken before it runs, so an `enqueue_missing_drawers` call
    /// inside it does not run it again. Compiled only under `cfg(test)` or the
    /// `test-seams` feature.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn set_reindex_pass_start_hook_for_tests(
        &mut self,
        hook: impl FnOnce(&mut EstateCoordinator) + Send + 'static,
    ) {
        self.reindex_pass_start_hook_for_tests = Some(Box::new(hook));
    }
}
