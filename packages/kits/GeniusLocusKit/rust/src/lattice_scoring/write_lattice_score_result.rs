use super::derivation_checks::{artifact_valid, equals, policy_for_derivation};
use super::LatticeScoreScope;
use crate::derivations::{DerivationDisposition, DerivationResult, DerivationResultPart, DerivationSourceSnapshot,
    DerivationStore, SourceRevision};
use crate::lattice_suggestion_adapter::LatticeSuggestionAdapter as A;
use locus_kit::drawer::Drawer;
use persistence_kit::{IsolationLevel, StorageError};

pub(super) fn write_lattice_score_result(scope: &LatticeScoreScope<'_>, result: &DerivationResult, bytes: Vec<u8>,
    revision: SourceRevision, source: &Drawer, replacing: Option<&str>) -> Result<Option<DerivationDisposition>, String> {
    let (catalog, policy) = (scope.catalog, scope.policy);
    scope.derivations.stage_part(&DerivationResultPart::new(&result.result_id, A::ARTIFACT_ID, 0, bytes))
        .map_err(|e| e.to_string())?;
    let snapshot = DerivationSourceSnapshot::new(revision, &source.content, true, true);
    let prepared = scope.derivations.prepare(&result.result_id, Some(&snapshot), &policy_for_derivation(policy),
        Some(&|result, artifacts, source| Ok(artifact_valid(result, artifacts, source, catalog, policy))))
        .map_err(|e| e.to_string())?;
    if prepared.disposition != DerivationDisposition::Ready { return Ok(None); }
    let Some(prepared) = prepared.prepared else { return Ok(None) };
    let mut disposition = DerivationDisposition::Stale;
    scope.storage.transaction(IsolationLevel::Serializable, &mut |transaction| {
        let rows = transaction.row_store();
        let row = rows.query("drawers", Some(&equals("drawers", "id", &source.id)), &[], Some(1), None)?.into_iter().next();
        if let Some(snapshot) = row.as_ref().and_then(|row| A::snapshot(&scope.estate_id, &source.id, row)) {
            disposition = match replacing {
                Some(invalid) => DerivationStore::commit_replacing_invalid(&prepared, &snapshot, rows.as_ref(), invalid),
                None => DerivationStore::commit(&prepared, &snapshot, rows.as_ref()),
            }.map_err(|e| StorageError::InvalidQuery { detail: e.to_string() })?;
        }
        Ok(())
    }).map_err(|e| e.to_string())?;
    Ok(Some(disposition))
}
