// The typed fact re-derive pass: clears bit 28 on sources whose current typed
// result was filed under the retired revision.
use std::collections::BTreeMap;
use std::sync::Arc;

use fact_extraction_kit::FactShapeCatalog;
use genius_locus_kit::derivations::{DerivationIdentity, DerivationOutcome, DerivationStore, DerivationStoreError, FactDerivationAdapter};
use locus_kit::drawer_operational::{ContentKind, DrawerFeatureFlags};
use persistence_kit::{Column, OrderClause, OrderDirection, Storage, StoragePredicate, TypedValue};
use crate::require_schema_upgrade_admission;
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;

use super::{retired_typed_target_policy_revision, TypedFactRederiveError, TypedFactRederiveReport};
use crate::has_current_result::has_current_result;
use crate::source_drawer::source_drawer;

/// Pointers read per page, in pointer-ID order.
const PAGE_SIZE: usize = 256;

pub fn rederive_retired_typed_fact_results(storage: Arc<dyn Storage>, admission: Option<&SchemaUpgradeAdmission>)
    -> Result<TypedFactRederiveReport, TypedFactRederiveError> {
    require_schema_upgrade_admission(admission)?;
    let failure = |e: String| TypedFactRederiveError::Storage(e);
    let mut report = TypedFactRederiveReport::default();
    let declaration = DerivationStore::schema_declaration();
    if storage.current_schema_version_for(&declaration.kit_id).map_err(|e| failure(e.to_string()))? < 1 {
        return Ok(report);
    }
    let retired = retired_typed_target_policy_revision();
    let current_revision = FactDerivationAdapter::typed_target_policy_revision();
    let store = DerivationStore::new(storage.clone());
    let rows = storage.row_store();
    let mut after: Option<String> = None;
    loop {
        let predicate = after.as_ref().map(|id|
            StoragePredicate::Gt(Column::new("derivation_acceptance", "id"), TypedValue::Text(id.clone())));
        let pointers = rows.query("derivation_acceptance", predicate.as_ref(),
            &[OrderClause::new(Column::new("derivation_acceptance", "id"), OrderDirection::Ascending)], Some(PAGE_SIZE), None)
            .map_err(|e| failure(e.to_string()))?;
        for pointer in &pointers {
            report.examined += 1;
            let Some(TypedValue::Text(result_id)) = pointer.get("result_id") else { continue };
            // A pointer whose result row is gone (a discard or retraction that
            // arrived by sync), or whose envelope does not decode, carries no
            // work key to read; the receiver and the duty own those rows.
            let result = match store.result(result_id) {
                Ok(Some(result)) => result,
                Ok(None) | Err(DerivationStoreError::Invalid(_)) => continue,
                Err(e) => return Err(failure(e.to_string())),
            };
            let work = &result.work_key;
            if work.task_id != FactDerivationAdapter::TASK_ID
                || work.semantic_recipe_id != FactDerivationAdapter::TYPED_SEMANTIC_RECIPE_ID
                || work.catalog_id != FactShapeCatalog::CATALOG_ID
                || work.target_policy_revision != retired { continue }
            if !matches!(result.outcome, DerivationOutcome::CompleteWithResults | DerivationOutcome::CompleteEmpty) {
                report.incomplete += 1;
                continue;
            }
            if has_current_result(rows.as_ref(), work, &current_revision).map_err(failure)? {
                report.current += 1;
                continue;
            }
            let drawer = source_drawer(rows.as_ref(), &work.source_revision.source_id).map_err(failure)?;
            let Some((drawer, stored_id)) = drawer else { report.superseded += 1; continue };
            let (Some(TypedValue::Text(content)), Some(TypedValue::Bitmap(operational) | TypedValue::Int(operational)))
                = (drawer.get("content"), drawer.get("operationalBitmap")) else { report.superseded += 1; continue };
            // Content kind is operational bits 6-11 (`Drawer::content_kind`);
            // an unrecognised raw value reads as prose there too.
            let kind = ContentKind::from_raw((*operational >> 6) & 0x3f).raw_value();
            let tombstoned = matches!(drawer.get("tombstonedAt"), Some(value) if *value != TypedValue::Null);
            if tombstoned || DerivationIdentity::content_digest(content) != work.source_revision.content_digest
                || format!("content-kind:{kind}") != work.source_revision.context_revision {
                report.superseded += 1;
                continue;
            }
            if *operational & DrawerFeatureFlags::FACTS_EXTRACTED == 0
                || *operational & DrawerFeatureFlags::FACTS_REJECTED != 0 {
                report.already_owed += 1;
                continue;
            }
            // Bit 28 only; every other bit, bit 29 included, is kept.
            rows.update("drawers", BTreeMap::from([("operationalBitmap".to_string(),
                TypedValue::Bitmap(*operational & !DrawerFeatureFlags::FACTS_EXTRACTED))]),
                &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(stored_id))) // id-binding: stored-row key
                .map_err(|e| failure(e.to_string()))?;
            report.marked += 1;
        }
        match pointers.last().and_then(|p| p.get("id")) {
            Some(TypedValue::Text(last)) if pointers.len() == PAGE_SIZE => after = Some(last.clone()),
            _ => break,
        }
    }
    Ok(report)
}
