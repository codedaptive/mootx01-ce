use crate::derivations::{SourceRevision, WorkKey};
use crate::preferred_worker::ProviderUpgradeTicket;
use crate::preferred_worker_control::PreferredWorkerContext;
use locus_kit::drawer::Drawer;

pub(super) struct LatticeScoreOwed {
    pub(super) source: Drawer,
    pub(super) revision: SourceRevision,
    pub(super) work: WorkKey,
    pub(super) upgrade: Option<ProviderUpgradeTicket>,
    pub(super) upgrade_context: Option<PreferredWorkerContext>,
    pub(super) replacing: Option<String>,
}
