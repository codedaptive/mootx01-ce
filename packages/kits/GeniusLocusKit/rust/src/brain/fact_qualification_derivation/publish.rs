// brain/fact_qualification_derivation/publish.rs — the whole-source negative,
// scoped exclusion and template-selection publications.
use std::sync::Arc;
use fact_extraction_kit::{FactQualificationPolicy, FactQualifier, FactShapeCatalog};
use locus_kit::drawer::Drawer;
use persistence_kit::{Column, Storage, StoragePredicate as P, TypedValue as V};
use crate::derivations::{DerivationCoverage, DerivationDisposition, DerivationStore, SourceByteRange};

use super::FactQualificationDerivation;

impl FactQualificationDerivation {
    pub fn publish_negative(estate_id: &str, source: &Drawer, qualifier: &dyn FactQualifier,
        policy: &FactQualificationPolicy, language_hint: Option<&str>,
        storage: Arc<dyn Storage>, now: i64)
        -> Result<DerivationDisposition, String> {
        let shapes = FactShapeCatalog::SHAPES.iter().map(|shape| shape.id.into()).collect();
        Self::publish_scope(estate_id,source,qualifier,policy,language_hint,storage,now,shapes,
            SourceByteRange::new(0,source.content.len() as i64),false,None).map(|v|v.0)
    }

    pub fn publish_exclusions(estate_id:&str,source:&Drawer,qualifier:&dyn FactQualifier,
        policy:&FactQualificationPolicy,language_hint:Option<&str>,storage:Arc<dyn Storage>,now:i64,
        shapes:Vec<String>,scope:SourceByteRange)->Result<(DerivationDisposition,String),String> {
        Self::publish_scope(estate_id,source,qualifier,policy,language_hint,storage,now,shapes,scope,true,None)
    }

    pub fn publish_template_selection(estate_id:&str,source:&Drawer,qualifier:&dyn FactQualifier,
        policy:&FactQualificationPolicy,language_hint:Option<&str>,storage:Arc<dyn Storage>,now:i64,
        catalog_id:&str,mut selected_template_ids:Vec<String>,scope:SourceByteRange)
        ->Result<(DerivationDisposition,String,DerivationCoverage),String> {
        selected_template_ids.sort();selected_template_ids.dedup();
        let reason=format!("template-selection-v1:{}",serde_json::to_string(&(catalog_id,selected_template_ids,&scope)).map_err(|e|e.to_string())?);
        let shapes=FactShapeCatalog::SHAPES.iter().map(|s|s.id.into()).collect();
        let (disposition,digest)=Self::publish_scope(estate_id,source,qualifier,policy,language_hint,
            storage.clone(),now,shapes,scope,true,Some(reason))?;
        let rows=storage.row_store().query("derivation_acceptance",Some(&P::Eq(Column::new("derivation_acceptance","work_key_digest"),V::Text(digest.clone()))),&[],Some(1),None).map_err(|e|e.to_string())?;
        let Some(V::Text(id))=rows.first().and_then(|r|r.get("result_id")) else {return Err("template selection was not accepted".into())};
        let receipt=DerivationStore::new(storage).result(id).map_err(|e|e.to_string())?.ok_or("missing template selection")?;
        Ok((disposition,digest,receipt.coverage))
    }
}
