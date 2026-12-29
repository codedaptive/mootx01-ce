//! `CommunityTransferCoordinator::import_plan`:
//! `moot_community_transfer_import_plan`.
//!
//! No test file of its own: the Swift twins `import_plan_classifies_mixed_file`
//! and `import_plan_invariant_holds`, and
//! tests/integration/community_transfer/job_status.rs
//! (`import_plan_occupied_error_precedes_missing_source_file`) check it.

use serde_json::Value;
use uuid::Uuid;

use super::classify_import_file::classify_import_file;
use super::community_transfer_coordinator::CommunityTransferCoordinator;
use super::detect_format::detect_format;
use super::estate_fingerprint::estate_fingerprint;
use super::transfer_constants::UNEXPECTED_FAILURE;
use super::transfer_plan::TransferPlan;
use super::transfer_plan_outcome::TransferPlanOutcome;
use super::transfer_plan_record::TransferPlanRecord;
use crate::community::resolve_bookmark;

impl CommunityTransferCoordinator {
    /// Plans an import of the seed file the bookmark names, writing nothing
    /// to the estate (Swift `importPlan`): planned{plan}, or
    /// failed{unexpected-failure} when the bookmark names no file, the
    /// estate's occupied lineages cannot be read or the file cannot be read.
    /// Only a clean file is permitted: recognized format, something to
    /// import, and no duplicate, invalid or conflicting record. The clock is
    /// read once: the recall and the classification share that instant.
    pub fn import_plan(&self, bookmark: &[u8]) -> Value {
        self.planned_import(bookmark, self.now_ms())
            .unwrap_or_else(|| TransferPlanOutcome::Failed { reason: UNEXPECTED_FAILURE.to_owned() })
            .to_json()
    }

    fn planned_import(&self, bookmark: &[u8], now_ms: i64) -> Option<TransferPlanOutcome> {
        let path = resolve_bookmark(bookmark)?;
        let format = detect_format(&path);
        let occupied = self.estate.occupied_lineage_ids(now_ms).ok()?;
        let classification = classify_import_file(&path, &occupied, now_ms).ok()?;
        let plan_uuid = Uuid::new_v4().to_string();
        let estimated = classification.recognized_count.saturating_sub(classification.policy_exclusion_count);
        let permitted = format.recognized
            && estimated > 0
            && classification.format_valid
            && classification.duplicate_count == 0
            && classification.invalid_count == 0
            && classification.conflict_count == 0;
        let record = TransferPlanRecord {
            execution_permitted: permitted,
            estimated_transfer_count: estimated,
            source_url: Some(String::from_utf8(bookmark.to_vec()).ok()?),
            source_path: Some(path),
            ..TransferPlanRecord::default()
        };
        self.with_state(|state| state.plans.insert(plan_uuid.clone(), record))?;
        let plan = TransferPlan {
            format,
            candidate_count: classification.candidate_count,
            conflict_count: classification.conflict_count,
            invalid_count: classification.invalid_count,
            policy_exclusion_count: classification.policy_exclusion_count,
            estimated_transfer_count: estimated,
            execution_permitted: permitted,
            plan_token: format!("{plan_uuid}:{}", estate_fingerprint(&occupied)),
        };
        Some(TransferPlanOutcome::Planned { plan })
    }
}
