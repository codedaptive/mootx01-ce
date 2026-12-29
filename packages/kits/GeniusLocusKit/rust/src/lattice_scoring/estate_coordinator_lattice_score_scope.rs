use super::LatticeScoreScope;
use crate::derivations::DerivationStore;
use crate::lattice_suggestion_adapter::LatticeScorePolicy;
use crate::local_execution_eligibility::LocalExecutionRequest;
use crate::{EstateCoordinator, EstateHandle};
use lattice_lib::lattice_scoring::{LatticeLabelCatalog, LatticeScorer};

impl EstateCoordinator {
    pub(super) fn lattice_score_scope<'a>(&self, handle: &'a EstateHandle, scorer: &'a dyn LatticeScorer,
        catalog: &'a LatticeLabelCatalog, policy: &'a LatticeScorePolicy, request: LocalExecutionRequest, now_millis: i64)
        -> Result<LatticeScoreScope<'a>, String> {
        let storage = self.inventory_snapshot_storage(handle).map_err(|e| e.to_string())?;
        Ok(LatticeScoreScope { handle, scorer, catalog, policy, request, now_millis,
            estate_id: uuid::Uuid::from_bytes(handle.estate_uuid).to_string(),
            derivations: DerivationStore::new(storage.clone()), storage })
    }
}
