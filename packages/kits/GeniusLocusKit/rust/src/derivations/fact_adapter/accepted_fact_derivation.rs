//! The coordinator's accepted-fact reads: the accepted fact derivation and its rejection
//! reason counts.

use std::collections::BTreeMap;

use crate::derivations::{DerivationAcceptancePolicy, DerivationResult, DerivationSourceSnapshot, DerivationStore};
use super::fact_rejection_code::fact_rejection_code;
use super::FactDerivationAdapter;

impl crate::coordinator::EstateCoordinator {
    /// Bounded diagnostics from the accepted typed artifact; older artifacts have no counts.
    pub fn accepted_fact_rejection_reason_counts(&self,handle:&crate::handle::EstateHandle,source_id:&str)
        -> Result<BTreeMap<String,i64>,crate::coordinator::GeniusLocusKitError> {
        let error=|reason:String| crate::coordinator::GeniusLocusKitError::UnderlyingEstateFailure {reason};
        let Some(result)=self.accepted_fact_derivation(handle,source_id)? else {return Ok(BTreeMap::new())};
        if result.work_key.semantic_recipe_id!=FactDerivationAdapter::TYPED_SEMANTIC_RECIPE_ID {return Ok(BTreeMap::new())}
        let Some(storage)=self.storages.get(handle) else {return Ok(BTreeMap::new())};
        let Some(source)=self.estate_for(handle)?.get_drawer(source_id).map_err(|e|error(e.to_string()))? else {return Ok(BTreeMap::new())};
        let work=&result.work_key;
        let snapshot=DerivationSourceSnapshot::new(work.source_revision.clone(),&source.content,source.is_fact_extraction_source(),true);
        let policy=DerivationAcceptancePolicy::new(&work.task_id,&work.semantic_recipe_id,&work.catalog_id,
            &work.target_policy_revision,BTreeMap::from([(result.quality_profile_id.clone(),1)]));
        let validator=|_:&DerivationResult,artifacts:&BTreeMap<String,Vec<u8>>,_:&DerivationSourceSnapshot| {
            Ok(artifacts.get("canonical-facts-v1").is_some_and(|bytes|serde_json::from_slice::<serde_json::Value>(bytes).is_ok()))
        };
        let prepared=DerivationStore::new(storage.clone()).prepare(&result.result_id,Some(&snapshot),&policy,Some(&validator)).map_err(|e|error(e.to_string()))?;
        let Some(bytes)=prepared.prepared.as_ref().and_then(|value|value.artifacts().get("canonical-facts-v1")) else {return Ok(BTreeMap::new())};
        let value:serde_json::Value=serde_json::from_slice(bytes).map_err(|e|error(e.to_string()))?;
        let mut counts=BTreeMap::<String,i64>::new();
        if let Some(values)=value.get("rejectionReasonCounts").and_then(|v|v.as_object()) {
            for (key,value) in values {
                if let Some(value)=value.as_i64().filter(|v|*v>0) {
                    let count=counts.entry(fact_rejection_code(key).into()).or_default();
                    *count=(*count+value.min(1_000_000)).min(1_000_000);
                }
            }
        }
        Ok(counts)
    }

    pub fn accepted_fact_derivation(&self,handle:&crate::handle::EstateHandle,source_id:&str)
        -> Result<Option<DerivationResult>,crate::coordinator::GeniusLocusKitError> {
        use crate::coordinator::GeniusLocusKitError;
        let error=|reason:String| GeniusLocusKitError::UnderlyingEstateFailure { reason };
        let estate=self.estate_for(handle)?;
        let Some(storage)=self.storages.get(handle) else { return Ok(None); };
        let Some(source)=estate.get_drawer(source_id).map_err(|e|error(e.to_string()))? else { return Ok(None); };
        if !source.is_fact_extraction_source() { return Ok(None); }
        if !locus_kit::fact_derivation_binding::FactDerivationBindingStore::has_protocol_schema_with_acceptance_source(storage.as_ref(),
            Some(&crate::glk_fact_derivation_acceptance_source::GlkFactDerivationAcceptanceSource::new(storage.clone())))
            .map_err(|e|error(e.to_string()))? { return Ok(None); }
        let derivations=DerivationStore::new(storage.clone());
        let estate_id=uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
        let extractor=self.fact_extractors.get(handle);
        if extractor.is_none() || extractor.is_some_and(|provider|provider.as_shaped().is_some()) {
            let typed=derivations.accepted(&FactDerivationAdapter::typed_work_key(&estate_id,&source)).map_err(|e|error(e.to_string()))?;
            if typed.is_some() || extractor.is_some() { return Ok(typed); }
        }
        derivations.accepted(&FactDerivationAdapter::work_key(&estate_id,&source)).map_err(|e|error(e.to_string()))
    }
}
