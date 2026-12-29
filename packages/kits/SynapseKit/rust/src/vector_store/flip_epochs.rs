//! `VectorStore`: registry flip epochs and HNSW membership stamps.

use super::*;

impl VectorStore {
    // ── Shadow-swap helpers (visible to the parent module) ────────────────

    /// The current flip epoch, read before a registry read made without the
    /// state lock; pass it to `registry_read_is_committed` before caching.
    pub(super) fn registry_flip_epoch(&self) -> Result<u64, SynapseKitError> {
        Ok(self.state.lock()
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?
            .registry_flip_epoch)
    }

    /// True when a registry read that started at `epoch` saw only committed
    /// state: no publish flip's transaction was open at any point during the
    /// read. Only such a read may fill a registry cache.
    pub(super) fn registry_read_is_committed(state: &HotState, epoch: u64) -> bool {
        state.registry_flips_open == 0 && state.registry_flip_epoch == epoch
    }

    // ── HNSW install guard (SPEC B-13h) ───────────────────────────────────

    /// The HNSW membership stamp of `model_id` in `state`.
    pub(super) fn hnsw_membership_stamp(state: &HotState, model_id: &str) -> HnswMembershipStamp {
        HnswMembershipStamp {
            all: state.hnsw_membership_epoch_all,
            model: state.hnsw_membership_epochs.get(model_id).copied().unwrap_or(0),
        }
    }

    /// Stamp the HNSW membership of `model_id`. A rebuild or load takes it
    /// before its table read; at its install, under the lock, a stamp that no
    /// longer equals `hnsw_membership_stamp` abandons the install.
    pub(super) fn hnsw_membership_stamp_now(&self, model_id: &str) -> Result<HnswMembershipStamp, SynapseKitError> {
        let state = self.state.lock()
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        Ok(Self::hnsw_membership_stamp(&state, model_id))
    }

    /// Advance `model_id`'s install guard for a serving-row change, a lane
    /// invalidation, or a conservatively classified commit observation. Callers
    /// hold the hot-state lock; observation need not mirror or drop a lane.
    pub(super) fn bump_hnsw_membership(state: &mut HotState, model_id: &str) {
        let epoch = state.hnsw_membership_epochs.entry(model_id.to_string()).or_insert(0);
        *epoch = epoch.wrapping_add(1);
    }

    /// Record a change that drops every model's HNSW lane at once.
    pub(super) fn bump_all_hnsw_membership(state: &mut HotState) {
        state.hnsw_membership_epoch_all = state.hnsw_membership_epoch_all.wrapping_add(1);
    }
}
