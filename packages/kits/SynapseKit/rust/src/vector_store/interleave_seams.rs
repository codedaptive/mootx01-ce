//! `VectorStore`: test-only install and write-mirror interleave seams.

use super::*;

impl VectorStore {
    /// Test-only: arm the one-shot install interleave seam at `site`. The
    /// next rebuild (`Rebuild`), query-path load (`Load`) or exact float-index
    /// build (`ExactBuild`) runs `hook` between its table read and its
    /// install: with the state lock released for a rebuild or load, held for
    /// the exact build (see `run_hnsw_install_interleave_locked`).
    #[cfg(test)]
    pub(crate) fn arm_hnsw_install_interleave(
        &self,
        site: HnswInstallSite,
        hook: impl FnOnce(&VectorStore) + Send + 'static,
    ) {
        let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
        state.hnsw_install_interleave = Some((site, Box::new(hook)));
    }

    /// Run and clear the armed install interleave seam when it names `site`;
    /// otherwise do nothing. Must NOT be called with the state mutex held.
    #[cfg(test)]
    pub(super) fn run_hnsw_install_interleave(&self, site: HnswInstallSite) -> Result<(), SynapseKitError> {
        let hook = {
            let mut state = self.state.lock()
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            match state.hnsw_install_interleave.take() {
                Some((armed, hook)) if armed == site => Some(hook),
                other => {
                    state.hnsw_install_interleave = other;
                    None
                }
            }
        };
        if let Some(hook) = hook {
            hook(self);
        }
        Ok(())
    }

    /// Run and clear the armed install interleave seam when it names `site`,
    /// with the state lock held by the caller, whose guarded state is
    /// `state`; otherwise do nothing. The exact float-index build runs the
    /// seam this way because it holds the lock from its table read to its
    /// install. The hook must not call a method that takes the state lock:
    /// that call would wait on the build, which is waiting on the hook.
    #[cfg(test)]
    pub(super) fn run_hnsw_install_interleave_locked(&self, state: &mut HotState, site: HnswInstallSite) {
        match state.hnsw_install_interleave.take() {
            Some((armed, hook)) if armed == site => hook(self),
            other => state.hnsw_install_interleave = other,
        }
    }

    /// Test-only: arm the one-shot write-mirror interleave seam at `site`. The
    /// next write that reaches `site` runs `hook` there, with the state lock
    /// released: `Routed` is reached by every `upsert_vector_row` call,
    /// `DeleteBegun` by `delete_and_tombstone`, and `Committed` by `add_payload` and
    /// the `add_payloads` mirror path.
    #[cfg(test)]
    pub(crate) fn arm_write_mirror_interleave(
        &self,
        site: WriteMirrorSite,
        hook: impl FnOnce(&VectorStore) + Send + 'static,
    ) {
        let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
        state.write_mirror_interleave = Some((site, Box::new(hook)));
    }

    /// Run and clear the armed write-mirror interleave seam when it names
    /// `site`; otherwise do nothing. Must NOT be called with the state mutex
    /// held.
    #[cfg(test)]
    pub(super) fn run_write_mirror_interleave(&self, site: WriteMirrorSite) -> Result<(), SynapseKitError> {
        let hook = {
            let mut state = self.state.lock()
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            match state.write_mirror_interleave.take() {
                Some((armed, hook)) if armed == site => Some(hook),
                other => {
                    state.write_mirror_interleave = other;
                    None
                }
            }
        };
        if let Some(hook) = hook {
            hook(self);
        }
        Ok(())
    }
}
