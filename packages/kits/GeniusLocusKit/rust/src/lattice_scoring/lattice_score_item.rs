use crate::derivations::{SourceRevision, WorkKey};
use crate::preferred_worker::ProviderUpgradeTicket;
use lattice_lib::lattice_scoring::LatticeScoreRequest;
use locus_kit::drawer::Drawer;

pub(crate) struct LatticeScoreItem {
    pub(crate) source: Drawer,
    pub(crate) revision: SourceRevision,
    pub(crate) work: WorkKey,
    pub(crate) upgrade: Option<ProviderUpgradeTicket>,
    pub(crate) replacing: Option<String>,
    pub(crate) first_owed_at: i64,
    pub(crate) device_id: String,
    pub(crate) score_request: LatticeScoreRequest,
}
