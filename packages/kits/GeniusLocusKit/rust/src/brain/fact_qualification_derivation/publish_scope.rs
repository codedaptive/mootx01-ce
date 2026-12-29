// brain/fact_qualification_derivation/publish_scope.rs — stages, prepares and
// commits one qualification receipt under the stored-source pin.
use std::{collections::BTreeMap, sync::Arc};
use fact_extraction_kit::{FactQualificationPolicy, FactQualifier, FactShapeCatalog};
use locus_kit::drawer::Drawer;
use persistence_kit::{Column, IsolationLevel, Storage, StoragePredicate as P, TypedValue as V};
use crate::derivations::{DerivationAcceptancePolicy, DerivationCoverage, DerivationDisposition,
    DerivationOutcome, DerivationResult, DerivationSourceSnapshot, DerivationStore, SourceByteRange};

use super::FactQualificationDerivation;

impl FactQualificationDerivation {
    pub(super) fn publish_scope(estate_id:&str,source:&Drawer,qualifier:&dyn FactQualifier,
        policy:&FactQualificationPolicy,language_hint:Option<&str>,storage:Arc<dyn Storage>,now:i64,
        mut shapes:Vec<String>,scope:SourceByteRange,scoped:bool,selection:Option<String>)->Result<(DerivationDisposition,String),String> {
        shapes.sort();shapes.dedup();
        let mut work = Self::work_key(estate_id,source,qualifier,policy,language_hint);
        let mut omitted=vec![];
        let reason=if scoped {
            work=Self::scoped_work_key(work,&shapes,&scope);
            if scope.start>0 {omitted.push(SourceByteRange::new(0,scope.start));}
            if scope.end<source.content.len() as i64 {omitted.push(SourceByteRange::new(scope.end,source.content.len() as i64));}
            Some(format!("qualification-scope-v1:{}:{}",scope.start,scope.end))
        } else {None};
        let ranges=shapes.iter().map(|shape|(shape.clone(),vec![scope.clone()])).collect();
        let is_selection=selection.is_some();
        let coverage=DerivationCoverage::new(shapes,ranges,omitted,true,selection.or(reason));
        if is_selection {
            let base=Self::work_key(estate_id,source,qualifier,policy,language_hint);
            work.target_policy_revision=coverage.template_selection_policy_revision(&base.target_policy_revision).ok_or("invalid template selection")?;
        }
        if scoped && !is_selection && coverage.qualification_scope(source.content.len()).is_none() {return Err("invalid exclusion scope".into());}
        let work_digest=work.digest().map_err(|e|e.to_string())?;
        let envelope = DerivationResult::new(work.clone(),"local",qualifier.package_id(),
            qualifier.provider_recipe_id(),&policy.profile_id,if is_selection {DerivationOutcome::CompleteEmpty} else {DerivationOutcome::FilteredNegative},
            coverage,vec![],now).map_err(|error|error.to_string())?;
        let derivations = DerivationStore::new(storage.clone());
        derivations.stage(&envelope).map_err(|error|error.to_string())?;
        let snapshot = DerivationSourceSnapshot::new(work.source_revision.clone(),&source.content,
            source.is_fact_extraction_source()
                && source.content_kind() != locus_kit::drawer_operational::ContentKind::FingerprintOnly
                && source.content_kind() != locus_kit::drawer_operational::ContentKind::Dataset,true);
        let acceptance = DerivationAcceptancePolicy::new(Self::TASK_ID,Self::SEMANTIC_RECIPE_ID,
            FactShapeCatalog::CATALOG_ID,&work.target_policy_revision,
            BTreeMap::from([(policy.profile_id.clone(),1)]));
        let prepared = derivations.prepare(&envelope.result_id,Some(&snapshot),&acceptance,None)
            .map_err(|error|error.to_string())?;
        let candidate = prepared.prepared.ok_or_else(|| format!("qualification not ready: {:?}",prepared.reason))?;
        let mut disposition = DerivationDisposition::Stale;
        storage.transaction(IsolationLevel::Serializable,&mut |tx| {
            let rows = tx.row_store();
            let matches = rows.query("drawers",Some(&P::And(vec![
                P::Eq(Column::new("drawers","id"),V::Text(source.id.clone())),
                P::Eq(Column::new("drawers","content"),V::Text(source.content.clone())),
                P::Eq(Column::new("drawers","adjectiveBitmap"),V::Bitmap(source.adjective_bitmap)),
                P::Eq(Column::new("drawers","provenance"),V::Bitmap(source.provenance)),
                P::IsNull(Column::new("drawers","tombstonedAt")),
            ])),&[],Some(1),None)?;
            let current_kind = matches.first().and_then(|row| row.get("operationalBitmap"))
                .and_then(|value| match value { V::Bitmap(value) | V::Int(value) => Some((value >> 6) & 63), _ => None });
            // The equality pin above makes the public predicate on source
            // describe the stored row, including its state and tombstone guard.
            if source.is_fact_extraction_source() && current_kind == Some(source.content_kind().raw_value()) {
                disposition=DerivationStore::commit(&candidate,&snapshot,rows.as_ref())
                    .map_err(|error|persistence_kit::StorageError::BackendError { underlying: error.to_string() })?;
            }
            Ok(())
        }).map_err(|error|error.to_string())?;
        Ok((disposition,work_digest))
    }
}
