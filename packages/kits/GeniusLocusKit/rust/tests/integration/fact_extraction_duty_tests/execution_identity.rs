use std::sync::Arc;

use fact_extraction_kit::contract::{
    FactExtractionError, FactExtractionRequest, FactExtractionResponse, FactExtractor,
    FactExtractorModelSpec,
};
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::estate_types::OwnerCredentials;

use super::support::{capture, spec, EstateDir, FakeExtractor, NOW, SOURCE};

#[test]
fn sqlite_effective_execution_identity_reopens_completed_sources_only_when_changed() {
    use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
    struct Versioned { inner:FakeExtractor, identity:String }
    impl FactExtractor for Versioned {
        fn spec(&self)->&FactExtractorModelSpec { self.inner.spec() }
        fn execution_identity(&self)->Option<String> { Some(self.identity.clone()) }
        fn extract(&self,r:&FactExtractionRequest)->Result<FactExtractionResponse,FactExtractionError>{self.inner.extract(r)}
    }
    struct Qualifier;
    impl fact_extraction_kit::FactQualifier for Qualifier {
        fn package_id(&self)->&str {"classifier-package"}
        fn provider_recipe_id(&self)->&str {"classifier-v1"}
        fn task_recipe_id(&self)->&str {"filter-v1"}
        fn qualify(&self,_:&fact_extraction_kit::FactQualificationRequest)->Result<fact_extraction_kit::FactQualificationResult,FactExtractionError>{Err(FactExtractionError::Unavailable("shadow test".into()))}
    }
    let dir=EstateDir::new("identity-duty");let path=dir.database();
    let store=Arc::new(SqliteDrawerStore::from_path(path.to_str().unwrap(),NOW,None,5.0).unwrap());
    let mut coordinator=EstateCoordinator::new();
    let handle=coordinator.open(store.clone() as Arc<dyn DrawerStore>,OwnerCredentials::new("identity-duty"),0,100).unwrap();
    genius_locus_kit::hydration::open_estate_layout(store.storage().unwrap().as_ref()).unwrap();
    coordinator.permit_fact_extraction_for_testing(&handle,NOW).unwrap();
    let source=capture(&coordinator,&handle,SOURCE);
    for identity in ["native-q4/batch1/bank2","native-q8/batch1/bank2","native-q8/batch14/bank2","native-q8/batch14/bank3"] {
        let extractor:Arc<dyn FactExtractor>=Arc::new(Versioned{inner:FakeExtractor{spec:spec(),empty:false,grounded:true},identity:identity.into()});
        coordinator.activate_fact_extractor(extractor.clone(),"same-checkpoint",&handle).unwrap();
        assert!(!store.get_drawer(&source).unwrap().unwrap().are_facts_extracted());
        assert_eq!(coordinator.run_fact_extraction_batch(&handle,16,NOW).unwrap().completed_sources,1);
        assert_eq!(coordinator.activate_fact_extractor(extractor,"same-checkpoint",&handle).unwrap(),0);
        assert!(store.get_drawer(&source).unwrap().unwrap().are_facts_extracted());
        assert_eq!(coordinator.run_fact_extraction_batch(&handle,16,NOW).unwrap().completed_sources,0);
    }
    let policy=fact_extraction_kit::FactQualificationPolicy::shadow("profile",vec!["en".into()],0.8,0.1);
    coordinator.activate_fact_qualifier(Arc::new(Qualifier),policy.clone(),Some("en".into()),&handle).unwrap();
    assert!(!store.get_drawer(&source).unwrap().unwrap().are_facts_extracted());
    assert_eq!(coordinator.run_fact_extraction_batch(&handle,16,NOW).unwrap().completed_sources,1);
    coordinator.activate_fact_qualifier(Arc::new(Qualifier),policy.clone(),Some("en".into()),&handle).unwrap();
    assert!(store.get_drawer(&source).unwrap().unwrap().are_facts_extracted());
    coordinator.activate_fact_qualifier(Arc::new(Qualifier),policy,Some("fr".into()),&handle).unwrap();
    assert!(!store.get_drawer(&source).unwrap().unwrap().are_facts_extracted());
    assert_eq!(coordinator.run_fact_extraction_batch(&handle,16,NOW).unwrap().completed_sources,1);
}
