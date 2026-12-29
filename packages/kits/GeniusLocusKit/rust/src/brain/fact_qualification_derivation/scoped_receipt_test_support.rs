// brain/fact_qualification_derivation/scoped_receipt_test_support.rs — the
// scoped-receipt tests' qualifier, estate fixture and citing fact result.
use std::{collections::BTreeMap, sync::Arc};
use fact_extraction_kit::{FactExtractionError, FactQualificationMode, FactQualificationPolicy,
    FactQualificationRequest, FactQualificationResult, FactQualifier};
use locus_kit::drawer::Drawer;
use locus_kit::{drawer_store::DrawerStore,drawer_store_sqlite::SqliteDrawerStore,
    estate_types::{OwnerCredentials,LatticeAnchor},drawer_operational::CaptureChannel,frames::CaptureFrame};
use persistence_kit::{Column, Storage, StoragePredicate as P, TypedValue as V};
use crate::derivations::{DerivationAcceptancePolicy, DerivationCoverage, DerivationOutcome, DerivationResult,
    DerivationStore, FactDerivationAdapter, SourceByteRange};
use crate::EstateCoordinator;

use super::FactQualificationDerivation;

pub(super) struct Qualifier;
impl FactQualifier for Qualifier {
    fn package_id(&self)->&str {"scoped-test-package"}
    fn provider_recipe_id(&self)->&str {"scoped-test-recipe"}
    fn task_recipe_id(&self)->&str {"scoped-test-task"}
    fn qualify(&self,_:&FactQualificationRequest)->Result<FactQualificationResult,FactExtractionError> {
        panic!("receipt regression receives an already computed decision")
    }
}
/// A temporary estate directory removed when the test ends.
pub(super) struct TempEstate(std::path::PathBuf);
impl Drop for TempEstate { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

/// A SQLite estate (its queue sibling holds the acceptance cursor) with one
/// captured source and one scoped qualification receipt published and
/// accepted locally; the receipt's pointer is then removed, so the
/// receiver sees it as a received row not accepted yet.
pub(super) struct Receiving { pub(super) _dir: TempEstate, pub(super) coordinator: EstateCoordinator, pub(super) handle: crate::EstateHandle,
    pub(super) storage: Arc<dyn Storage>, pub(super) source: Drawer, pub(super) receipt: DerivationResult, pub(super) digest: String,
    pub(super) policies: crate::derivation_receiver::DerivationReceiverPolicies }
pub(super) fn receiving() -> Receiving {
    let dir=std::env::temp_dir().join(format!("acceptance-cursor-{}",uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let guard=TempEstate(dir.clone());
    let path=dir.join("estate.sqlite");
    SqliteDrawerStore::from_path(path.to_str().unwrap(),1000,None,5.0).unwrap()
        .set_meta("estate_uuid","3f0b6a52-8c1d-4e27-9a64-0d5e7c21b9f3").unwrap();
    let store=Arc::new(SqliteDrawerStore::from_path(path.to_str().unwrap(),1000,None,5.0).unwrap());
    let storage=store.storage().unwrap();let mut coordinator=EstateCoordinator::new();
    let handle=coordinator.open(store.clone() as Arc<dyn DrawerStore>,OwnerCredentials::new("acceptance-cursor"),0,100).unwrap();
    crate::hydration::open_estate_layout(storage.as_ref()).unwrap();
    locus_kit::drawer_id_mint::set_sequential_drawer_ids(true);
    let source=coordinator.capture(&handle,CaptureFrame::new("First chunk. Birthday in second chunk.",
        CaptureChannel::Typed,"fixture",LatticeAnchor::udc("004"),"test","test"),1000).unwrap();
    locus_kit::drawer_id_mint::set_sequential_drawer_ids(false);
    let estate_id=uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
    let policy=FactQualificationPolicy {mode:FactQualificationMode::Filter,profile_id:"scope-test".into(),
        qualified_for_filtering:true,languages:vec!["en".into()],positive_threshold:0.8,negative_threshold:0.2};
    let (_,digest)=FactQualificationDerivation::publish_exclusions(&estate_id,&source,&Qualifier,&policy,
        Some("en"),storage.clone(),1001,vec!["birthday".into(),"work".into()],SourceByteRange::new(0,12)).unwrap();
    let pointers=storage.row_store().query("derivation_acceptance",Some(&P::Eq(Column::new("derivation_acceptance","work_key_digest"),V::Text(digest.clone()))),&[],Some(1),None).unwrap();
    let Some(V::Text(id))=pointers[0].get("result_id") else {panic!("accepted id")};
    let receipt=DerivationStore::new(storage.clone()).result(id).unwrap().unwrap();
    storage.row_store().delete("derivation_acceptance",&P::Eq(Column::new("derivation_acceptance","work_key_digest"),V::Text(digest.clone()))).unwrap();
    let whole=FactQualificationDerivation::work_key(&estate_id,&source,&Qualifier,&policy,Some("en"));
    let base=DerivationAcceptancePolicy::new(&whole.task_id,&whole.semantic_recipe_id,&whole.catalog_id,
        &whole.target_policy_revision,BTreeMap::from([(policy.profile_id.clone(),1)]));
    let policies=crate::derivation_receiver::DerivationReceiverPolicies::new(vec![base],vec![]);
    Receiving {_dir:guard,coordinator,handle,storage,source,receipt,digest,policies}
}
/// A complete typed fact result citing the receipt's scoped exclusion,
/// staged with a result ID that sorts before (`before`) or after the
/// receipt's, and the policies that accept both.
pub(super) fn citing_fact(r: &Receiving, before: bool) -> (DerivationResult, crate::derivation_receiver::DerivationReceiverPolicies) {
    let estate_id=uuid::Uuid::from_bytes(r.handle.estate_uuid).to_string();
    let work=FactDerivationAdapter::typed_work_key(&estate_id,&r.source);
    let n=r.source.content.len() as i64;
    for created_at in 0..4096 {
        let fact=DerivationResult::new(work.clone(),"test","test","test","test",DerivationOutcome::CompleteEmpty,
            DerivationCoverage::new(vec!["birthday".into(),"work".into()],
                BTreeMap::from([("birthday".into(),vec![SourceByteRange::new(0,n)]),("work".into(),vec![SourceByteRange::new(0,n)])]),
                vec![],true,Some(format!("qualified-exclusions-v2:{}@0:12=birthday,work",r.digest))),vec![],created_at).unwrap();
        if (fact.result_id < r.receipt.result_id) != before { continue; }
        DerivationStore::new(r.storage.clone()).stage(&fact).unwrap();
        let mut accepted=r.policies.accepted.clone();
        accepted.push(DerivationAcceptancePolicy::new(&work.task_id,&work.semantic_recipe_id,&work.catalog_id,
            &work.target_policy_revision,BTreeMap::from([("test".to_string(),1)])));
        return (fact,crate::derivation_receiver::DerivationReceiverPolicies::new(accepted,vec![]));
    }
    panic!("no created_at gives the wanted order")
}
