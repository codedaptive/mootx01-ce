//! `normalize_derivation_outcome_spellings`: rewrites every camelCase outcome.

use std::collections::BTreeMap;
use std::sync::Arc;
use genius_locus_kit::derivations::DerivationStore;
use persistence_kit::{Column, Storage, StoragePredicate, TypedValue};
use crate::require_schema_upgrade_admission;
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;

use super::{stored_outcome_spelling, DerivationOutcomeSpellingError, DerivationOutcomeSpellingReport,
    DERIVATION_OUTCOME_REWRITES};

pub fn normalize_derivation_outcome_spellings(storage: Arc<dyn Storage>, admission: Option<&SchemaUpgradeAdmission>)
    -> Result<DerivationOutcomeSpellingReport, DerivationOutcomeSpellingError> {
    require_schema_upgrade_admission(admission)?;
    let failure = |e: persistence_kit::StorageError| DerivationOutcomeSpellingError::Storage(e.to_string());
    let mut report = DerivationOutcomeSpellingReport::default();
    if storage.current_schema_version_for(&DerivationStore::schema_declaration().kit_id).map_err(failure)? == 0 {
        return Ok(report);
    }
    let rows = storage.row_store();
    for (from, to) in DERIVATION_OUTCOME_REWRITES {
        for table in ["derivation_results", "derivation_acceptance"] {
            let rewritten = rows.update(table, BTreeMap::from([("outcome".to_string(), TypedValue::Text(stored_outcome_spelling(to)))]),
                &StoragePredicate::Eq(Column::new(table, "outcome"), TypedValue::Text(from.into()))).map_err(failure)?;
            if table == "derivation_results" { report.results += rewritten } else { report.acceptances += rewritten }
        }
    }
    Ok(report)
}
