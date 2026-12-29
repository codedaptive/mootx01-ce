// estate_manifest_policy_store/estate_manifest_dreaming_policy_store.rs
//
// `EstateManifestDreamingPolicyStore`: the struct, its constructor and its
// `DreamingPolicyStore` impl.

use genius_locus_kit::EstateHandle;

use crate::dreaming_cycle::{
    DreamingDaemonState, DreamingPolicy, DreamingPolicyLoadError, DreamingPolicyStore,
};
use crate::solver_bandit::SolverBandit;

use super::keys;
use super::load_value::load_value;
use super::save_value::save_value;
use super::try_load_value::try_load_value;
use super::CoordinatorAccess;

/// Manifest-backed `DreamingPolicyStore`: persists the dreaming policy, the
/// trigger-mode bandit and the daemon's cycle state to the manifest of the
/// estate `handle` addresses, through GLK `meta` / `set_meta`. The bandit and
/// daemon-state `load_*` methods return `None` on any failure;
/// `try_load_policy` returns `Err` for a GLK error or a poisoned coordinator
/// and `Ok(None)` for an absent or undecodable value. Saves drop failures.
pub struct EstateManifestDreamingPolicyStore<C: CoordinatorAccess> {
    coord: C,
    handle: EstateHandle,
}

impl<C: CoordinatorAccess> EstateManifestDreamingPolicyStore<C> {
    /// Construct a store over `coord` for the estate `handle` addresses.
    pub fn new(coord: C, handle: EstateHandle) -> Self {
        Self { coord, handle }
    }
}

impl<C: CoordinatorAccess> DreamingPolicyStore for EstateManifestDreamingPolicyStore<C> {
    fn try_load_policy(&self) -> Result<Option<DreamingPolicy>, DreamingPolicyLoadError> {
        try_load_value(&self.coord, &self.handle, keys::DREAMING_POLICY)
    }

    fn save_policy(&mut self, policy: DreamingPolicy) {
        save_value(&self.coord, &self.handle, keys::DREAMING_POLICY, &policy);
    }

    fn load_bandit(&self) -> Option<SolverBandit> {
        load_value(&self.coord, &self.handle, keys::DREAMING_BANDIT)
    }

    fn save_bandit(&mut self, bandit: SolverBandit) {
        save_value(&self.coord, &self.handle, keys::DREAMING_BANDIT, &bandit);
    }

    fn load_daemon_state(&self) -> Option<DreamingDaemonState> {
        load_value(&self.coord, &self.handle, keys::DREAMING_STATE)
    }

    fn save_daemon_state(&mut self, state: DreamingDaemonState) {
        save_value(&self.coord, &self.handle, keys::DREAMING_STATE, &state);
    }
}
