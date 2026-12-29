// preferred_worker/preferred_worker_store.rs — PreferredWorkerStore, the registration and claim
// tables.

use super::{record_revision_json, CoordinationPolicy, PreferredWorkerDecision, ProviderRegistration,
    WorkClaim, WorkerExecution};
use crate::derivations::{DerivationIdentity, WorkKey};
use persistence_kit::{Column, ColumnDeclaration as C, SchemaDeclaration, Storage,
    StoragePredicate, TableDeclaration, TypedValue};
use queuekit::HLC;
use std::{collections::BTreeMap, sync::Arc};

pub struct PreferredWorkerStore { storage: Arc<dyn Storage> }
impl PreferredWorkerStore {
    pub fn schema_declaration() -> SchemaDeclaration {
        SchemaDeclaration::new("GeniusLocusKitPreferredWorker",1,vec![
            TableDeclaration::new("model_provider_registrations",vec![C::text("id"),C::text("device_id"),
                C::text("task_id"),C::int("expires_at"),C::blob("payload"),C::blob("record_revision")],vec!["id".into()]),
            TableDeclaration::new("derivation_work_claims",vec![C::text("id"),C::text("work_key_digest"),C::text("source_id"),
                C::text("device_id"),C::int("expires_at"),C::blob("payload"),C::blob("record_revision")],vec!["id".into()]),
        ])
    }
    pub fn new(storage: Arc<dyn Storage>) -> Self { Self {storage} }
    pub fn register(&self,value:&ProviderRegistration,now:i64,policy:&CoordinationPolicy)->Result<(),String> {
        if !policy.is_valid() || now<0 || value.issued_at<0 || uuid::Uuid::parse_str(&value.id).is_err() || value.device_id.is_empty() || value.task_id.is_empty()
            || value.package_id.is_empty() || value.provider_recipe_id.is_empty() || value.quality_profile_id.is_empty()
            || value.authorized_scope_ref.is_empty() || value.language_set.is_empty()
            || value.issued_at > now.saturating_add(policy.future_skew_millis) || value.expires_at<=now
            || value.expires_at.saturating_sub(value.issued_at)>policy.registration_max_age_millis {
            return Err("invalid provider registration".into());
        }
        self.upsert("model_provider_registrations",&value.id,BTreeMap::from([
            ("device_id".into(),TypedValue::Text(value.device_id.clone())),
            ("task_id".into(),TypedValue::Text(value.task_id.clone())),
            ("expires_at".into(),TypedValue::Int(value.expires_at)),
            ("payload".into(),TypedValue::Blob(serde_json::to_vec(value).map_err(|e|e.to_string())?)),
            ("record_revision".into(),TypedValue::Blob(record_revision_json::bytes(value.record_revision)?)),
        ]))
    }
    pub fn registrations(&self,task_id:&str)->Result<Vec<ProviderRegistration>,String> {
        self.read("model_provider_registrations", "task_id",task_id)
    }
    pub fn claims(&self,work:&WorkKey)->Result<Vec<WorkClaim>,String> {
        self.read("derivation_work_claims","work_key_digest",&work.digest().map_err(|e|e.to_string())?)
    }
    pub fn claim(&self,work:&WorkKey,decision:&PreferredWorkerDecision,local_device_id:&str,
        now:i64,policy:&CoordinationPolicy)->Result<Option<WorkClaim>,String> {
        if !policy.is_valid() || now<0 || decision.execution!=WorkerExecution::Local || decision.selected_device_id.as_deref()!=Some(local_device_id) {
            return Ok(None);
        }
        let Some(registration_id)=decision.registration_id.as_ref() else {return Ok(None)};
        let digest=work.digest().map_err(|e|e.to_string())?;
        let existing=self.claims(work)?;
        if existing.iter().any(|c|c.expires_at>now
            && c.issued_at<=now.saturating_add(policy.future_skew_millis) && c.device_id!=local_device_id) {
            return Ok(None);
        }
        if let Some(held)=existing.iter().find(|c|c.device_id==local_device_id && c.registration_id==*registration_id
            && c.expires_at.saturating_sub(now)>policy.renew_before_expiry_millis) {return Ok(Some(held.clone()));}
        let id=DerivationIdentity::result_id(&DerivationIdentity::digest("moot.work-claim.v1",
            format!("{digest}|{local_device_id}").as_bytes())).map_err(|e|e.to_string())?;
        let value=WorkClaim {id:id.clone(),source_id:work.source_revision.source_id.clone(),work_key_digest:digest.clone(),device_id:local_device_id.into(),
            registration_id:registration_id.clone(),selection_policy_revision:policy.revision.clone(),
            issued_at:existing.iter().find(|c|c.device_id==local_device_id && c.expires_at>now).map(|c|c.issued_at).unwrap_or(now),expires_at:now.saturating_add(policy.claim_duration_millis),
            record_revision:HLC {physical_time:now,logical_count:0,node_id:0}};
        self.upsert("derivation_work_claims",&id,BTreeMap::from([
            ("work_key_digest".into(),TypedValue::Text(digest)),
            ("source_id".into(),TypedValue::Text(work.source_revision.source_id.clone())),
            ("device_id".into(),TypedValue::Text(local_device_id.into())),
            ("expires_at".into(),TypedValue::Int(value.expires_at)),
            ("payload".into(),TypedValue::Blob(serde_json::to_vec(&value).map_err(|e|e.to_string())?)),
            ("record_revision".into(),TypedValue::Blob(record_revision_json::bytes(value.record_revision)?)),
        ]))?;
        Ok(Some(value))
    }
    fn read<T:serde::de::DeserializeOwned>(&self,table:&str,column:&str,value:&str)->Result<Vec<T>,String> {
        self.storage.row_store().query(table,Some(&StoragePredicate::Eq(Column::new(table,column),
            TypedValue::Text(value.into()))),&[],None,None).map_err(|e|e.to_string())?.iter()
            .map(|row|match row.get("payload") { Some(TypedValue::Blob(bytes)) =>
                serde_json::from_slice(bytes).map_err(|e|e.to_string()),
                _=>Err("missing coordination payload".into()) }).collect()
    }
    fn upsert(&self,table:&str,id:&str,mut values:BTreeMap<String,TypedValue>)->Result<(),String> {
        values.insert("id".into(),TypedValue::Text(id.into()));
        self.storage.row_store().upsert(table,values,&["id".into()]).map_err(|e|e.to_string())?;
        Ok(())
    }
}
