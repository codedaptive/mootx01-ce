//! `CommunityTransferCoordinator::export_plan`:
//! `moot_community_transfer_export_plan`. Its tests are
//! tests/integration/community_transfer/export_plan.rs,
//! tests/integration/community_transfer/destination_exists.rs and the Swift
//! twins.

use locus_kit::provenance::Sensitivity;
use serde_json::Value;
use uuid::Uuid;

use super::community_transfer_coordinator::CommunityTransferCoordinator;
use super::estate_fingerprint::estate_fingerprint;
use super::export_entry_exists::export_entry_exists;
use super::resolve_scope::resolve_scope;
use super::transfer_constants::{DESTINATION_EXISTS, MOOT_JSON_FORMAT, POLICY_REFUSED, UNEXPECTED_FAILURE};
use super::transfer_format::TransferFormat;
use super::transfer_plan::TransferPlan;
use super::transfer_plan_outcome::TransferPlanOutcome;
use super::transfer_plan_record::TransferPlanRecord;
use super::validate_file_name::validate_file_name;
use crate::community::resolve_bookmark;

impl CommunityTransferCoordinator {
    /// Plans an export of `scope_token` to `file_name` in the directory the
    /// bookmark names, writing nothing (Swift `exportPlan`). In order: no
    /// location is failed{unexpected-failure}; a refused file name is
    /// denied{input-malformed} or denied{destination-forbidden}; an entry
    /// already at the target is denied{destination-exists}; an unknown scope
    /// is failed{policy-refused}; an estate read error is
    /// failed{unexpected-failure}; else planned{plan}. The clock is read
    /// once: both recalls share that instant.
    pub fn export_plan(&self, bookmark: &[u8], file_name: &str, scope_token: &str) -> Value {
        self.planned_export(bookmark, file_name, scope_token, self.now_ms()).to_json()
    }

    /// The candidates are every drawer the scope recalls at every tier, secret
    /// included; the exclusions are its restricted (private-tier) drawers
    /// unless the scope includes that tier. Secret is not counted as an
    /// exclusion here, though the export leaves it out (S-526 3a).
    fn planned_export(&self, bookmark: &[u8], file_name: &str, scope_token: &str, now_ms: i64) -> TransferPlanOutcome {
        let failed = |reason: &str| TransferPlanOutcome::Failed { reason: reason.to_owned() };
        let Some(dir) = resolve_bookmark(bookmark) else { return failed(UNEXPECTED_FAILURE) };
        if let Some(reason) = validate_file_name(file_name, &dir) {
            return TransferPlanOutcome::Denied { reason };
        }
        if export_entry_exists(&dir.join(file_name)) {
            return TransferPlanOutcome::Denied { reason: DESTINATION_EXISTS.to_owned() };
        }
        let Some(scope) = resolve_scope(scope_token) else { return failed(POLICY_REFUSED) };
        let Ok(in_scope) = self.estate.scope_sensitivities(scope, now_ms) else { return failed(UNEXPECTED_FAILURE) };
        let excluded = if scope.includes_private_tier() {
            0
        } else {
            in_scope.iter().filter(|sensitivity| **sensitivity == Sensitivity::Restricted).count()
        };
        let estimated = in_scope.len() - excluded;
        let Ok(occupied) = self.estate.occupied_lineage_ids(now_ms) else { return failed(UNEXPECTED_FAILURE) };
        let plan_uuid = Uuid::new_v4().to_string();
        let record = TransferPlanRecord {
            execution_permitted: estimated > 0,
            estimated_transfer_count: estimated,
            dest_url: String::from_utf8(bookmark.to_vec()).ok(),
            dest_dir: Some(dir),
            dest_file_name: Some(file_name.to_owned()),
            scope_token: Some(scope_token.to_owned()),
            ..TransferPlanRecord::default()
        };
        if self.with_state(|state| state.plans.insert(plan_uuid.clone(), record)).is_none() {
            return failed(UNEXPECTED_FAILURE);
        }
        let plan = TransferPlan {
            format: TransferFormat { name: MOOT_JSON_FORMAT.to_owned(), recognized: true },
            candidate_count: in_scope.len(),
            conflict_count: 0,
            invalid_count: 0,
            policy_exclusion_count: excluded,
            estimated_transfer_count: estimated,
            execution_permitted: estimated > 0,
            plan_token: format!("{plan_uuid}:{}", estate_fingerprint(&occupied)),
        };
        TransferPlanOutcome::Planned { plan }
    }
}
