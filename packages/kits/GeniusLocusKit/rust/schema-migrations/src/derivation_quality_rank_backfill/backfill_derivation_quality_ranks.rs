//! `backfill_derivation_quality_ranks`: gives each accepted result its pointer's rank.

use std::collections::BTreeMap;
use std::sync::Arc;
use genius_locus_kit::derivations::DerivationStore;
use persistence_kit::{Column, OrderClause, OrderDirection, Storage, StoragePredicate, TypedValue};
use crate::require_schema_upgrade_admission;
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;

use super::{DerivationQualityRankBackfillError, DerivationQualityRankBackfillReport};

/// Pointers read per page, in pointer-ID order.
const PAGE_SIZE: usize = 256;

pub fn backfill_derivation_quality_ranks(storage: Arc<dyn Storage>, admission: Option<&SchemaUpgradeAdmission>)
    -> Result<DerivationQualityRankBackfillReport, DerivationQualityRankBackfillError> {
    require_schema_upgrade_admission(admission)?;
    let failure = |e: persistence_kit::StorageError| DerivationQualityRankBackfillError::Storage(e.to_string());
    let mut report = DerivationQualityRankBackfillReport::default();
    let declaration = DerivationStore::schema_declaration();
    if storage.current_schema_version_for(&declaration.kit_id).map_err(failure)? < declaration.version {
        return Ok(report);
    }
    let rows = storage.row_store();
    let mut after: Option<String> = None;
    loop {
        let predicate = after.as_ref().map(|id|
            StoragePredicate::Gt(Column::new("derivation_acceptance", "id"), TypedValue::Text(id.clone())));
        let pointers = rows.query("derivation_acceptance", predicate.as_ref(),
            &[OrderClause::new(Column::new("derivation_acceptance", "id"), OrderDirection::Ascending)], Some(PAGE_SIZE), None)
            .map_err(failure)?;
        for pointer in &pointers {
            report.examined += 1;
            let (Some(TypedValue::Text(result_id)), Some(TypedValue::Int(rank))) = (pointer.get("result_id"), pointer.get("quality_rank")) else {
                report.missing += 1; continue;
            };
            let id_match = StoragePredicate::Eq(Column::new("derivation_results", "id"), TypedValue::Text(result_id.clone()));
            let Some(result) = rows.query("derivation_results", Some(&id_match), &[], Some(1), None).map_err(failure)?.into_iter().next() else {
                report.missing += 1; continue;
            };
            if result.get("quality_rank") == Some(&TypedValue::Int(*rank)) { report.current += 1; continue; }
            rows.update("derivation_results", BTreeMap::from([("quality_rank".to_string(), TypedValue::Int(*rank))]), &id_match)
                .map_err(failure)?;
            report.backfilled += 1;
        }
        match pointers.last().and_then(|p| p.get("id")) {
            Some(TypedValue::Text(last)) if pointers.len() == PAGE_SIZE => after = Some(last.clone()),
            _ => break,
        }
    }
    Ok(report)
}
