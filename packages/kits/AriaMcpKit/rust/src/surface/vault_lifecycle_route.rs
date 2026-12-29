//! The reply route of a data-mobility result.

use crate::v2::data_mobility::{V2DataMobilityResult, V2ReindexState};
use crate::v2::write_confirmation::{V2DataMobilityConfirmation, V2MaintenanceReply};

use super::reply_route::ReplyRoute;

/// A read (dataset query and stats, vault status and job) replies with its
/// text, which follows Swift (R-168/R-178, K-180); each write replies through
/// its confirmation builder, except a reindex that returned no rebuild receipt.
pub(super) fn vault_lifecycle_route(result: &V2DataMobilityResult) -> ReplyRoute {
    match result {
        V2DataMobilityResult::DatasetQuery(_) => ReplyRoute::AsIs("Dataset query complete.".to_owned()),
        V2DataMobilityResult::DatasetStats(_) => ReplyRoute::AsIs("Dataset statistics are available.".to_owned()),
        V2DataMobilityResult::VaultStatus(_) => ReplyRoute::AsIs("Vault manifest status is available.".to_owned()),
        V2DataMobilityResult::VaultJob(job) => ReplyRoute::AsIs(format!("Vault job {} status is available.", job.job_id)),
        V2DataMobilityResult::Reindex(V2ReindexState::Rebuilt(_)) => ReplyRoute::Write(V2MaintenanceReply::reindex),
        // A launch with no rebuild receipt (the synchronous selected lower never
        // returns one; Swift's reply always carries a receipt) says only that.
        V2DataMobilityResult::Reindex(V2ReindexState::Running | V2ReindexState::AlreadyRunning) =>
            ReplyRoute::AsIs("Returned a direct typed vault lifecycle result.".to_owned()),
        V2DataMobilityResult::ReclassifyFdc(_) => ReplyRoute::Write(V2DataMobilityConfirmation::reclassify),
        V2DataMobilityResult::PalaceImport(_) => ReplyRoute::Write(V2DataMobilityConfirmation::palace_import),
        V2DataMobilityResult::JsonImport(_) => ReplyRoute::Write(V2DataMobilityConfirmation::json_import),
        V2DataMobilityResult::DatasetFiled(_) => ReplyRoute::Write(V2DataMobilityConfirmation::file_dataset),
        V2DataMobilityResult::VaultExport(_) => ReplyRoute::Write(V2DataMobilityConfirmation::vault_export),
        V2DataMobilityResult::VaultImport(_) => ReplyRoute::Write(V2DataMobilityConfirmation::vault_import),
        V2DataMobilityResult::VaultReconcile(_) => ReplyRoute::Write(V2DataMobilityConfirmation::vault_reconcile),
    }
}
