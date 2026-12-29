use crate::derivations::DerivationStore;
use crate::lattice_suggestion_adapter::LatticeScorePolicy;
use crate::local_execution_eligibility::LocalExecutionRequest;
use crate::EstateHandle;
use lattice_lib::lattice_scoring::{LatticeLabelCatalog, LatticeScorer};
use persistence_kit::Storage;
use std::sync::Arc;

pub(super) struct LatticeScoreScope<'a> {
    pub(super) handle: &'a EstateHandle,
    pub(super) scorer: &'a dyn LatticeScorer,
    pub(super) catalog: &'a LatticeLabelCatalog,
    pub(super) policy: &'a LatticeScorePolicy,
    pub(super) request: LocalExecutionRequest,
    pub(super) now_millis: i64,
    pub(super) estate_id: String,
    pub(super) storage: Arc<dyn Storage>,
    pub(super) derivations: DerivationStore,
}
