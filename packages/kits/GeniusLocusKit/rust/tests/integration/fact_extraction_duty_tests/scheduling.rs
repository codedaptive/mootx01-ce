use std::sync::Arc;

use fact_extraction_kit::contract::{
    FactExtractionError, FactExtractionRequest, FactExtractionResponse, FactExtractor,
    FactExtractorModelSpec,
};
use locus_kit::drawer_store::DrawerStore;

use super::support::{capture, open, spec, FakeExtractor, NOW, SOURCE};

struct SelectivelyBlocked { inner: FakeExtractor, blocked_id: String }
impl FactExtractor for SelectivelyBlocked {
    fn spec(&self) -> &FactExtractorModelSpec { &self.inner.spec }
    fn extract(&self, request: &FactExtractionRequest) -> Result<FactExtractionResponse, FactExtractionError> {
        if request.source_id == self.blocked_id { return Err(FactExtractionError::Unavailable("model unavailable".into())); }
        self.inner.extract(request)
    }
}

/// With no extractor registered and no preferred-worker configuration every owed source gets the
/// same verdict, so the status counts them from the debt aggregate. The answer must equal what
/// visiting each owed source (paging the debt) reports.
#[test]
fn status_without_extractor_blocks_exactly_the_owed_sources() {
    let (coordinator, handle, store) = open();
    let ids: Vec<String> = (0..5).map(|n| capture(&coordinator, &handle, &format!("Person {n} likes tea number {n}."))).collect();
    store.set_facts_extracted_at(&ids[0], NOW).unwrap();
    let mut paged = 0;
    let mut cursor: Option<String> = None;
    loop {
        let page = store.fact_extraction_debt_batch(2, cursor.as_deref()).unwrap();
        if page.is_empty() { break; }
        cursor = page.last().map(|d| d.id.clone());
        paged += page.len();
    }
    assert_eq!(paged, 4);
    let status = coordinator.fact_extraction_work_status(&handle, NOW).unwrap();
    assert_eq!((status.blocked, status.runnable, status.waiting_resource), (paged, 0, 0));
}

#[test]
fn stale_recipe_cannot_publish_and_blocked_head_does_not_starve_later_sources() {
    let (mut coordinator, handle, store) = open();
    let mut ids = [capture(&coordinator, &handle, SOURCE),
        capture(&coordinator, &handle, "Bob's birthday is July 4th.")];
    ids.sort();
    coordinator.activate_fact_extractor(Arc::new(FakeExtractor {
        spec: spec(), empty: true, grounded: true,
    }), "old", &handle).unwrap();
    let stale = coordinator.prepare_fact_extraction_batch(&handle, 2, NOW).unwrap().unwrap();
    coordinator.activate_fact_extractor(Arc::new(SelectivelyBlocked {
        inner: FakeExtractor { spec: spec(), empty: true, grounded: true }, blocked_id: ids[0].clone(),
    }), "new", &handle).unwrap();
    assert_eq!(stale.run().unwrap().completed_sources, 0);
    assert_eq!(store.count_fact_extraction_debt().unwrap(), 2);
    assert_eq!(coordinator.run_fact_extraction_batch(&handle, 1, NOW).unwrap().failed_sources, 1);
    assert_eq!(coordinator.run_fact_extraction_batch(&handle, 1, NOW).unwrap().completed_sources, 1);
    let status = coordinator.fact_extraction_work_status(&handle, NOW).unwrap();
    assert_eq!((status.blocked, status.runnable, status.completed_empty), (1, 0, 1));
}

#[test]
fn explicit_fact_selection_uses_duty_publication_without_sweeping_other_sources() {
    let (mut coordinator,handle,store)=open();
    let selected=capture(&coordinator,&handle,SOURCE);
    let unrelated=capture(&coordinator,&handle,"This unrelated record must stay pending.");
    coordinator.activate_fact_extractor(Arc::new(FakeExtractor {spec:spec(),empty:false,grounded:true}),"selected-v1",&handle).unwrap();
    assert!(coordinator.prepare_fact_extraction_for_source_ids(&handle,&[],NOW).is_err());
    assert!(coordinator.prepare_fact_extraction_for_source_ids(&handle,&[selected.clone(),selected.clone()],NOW).is_err());
    assert!(coordinator.prepare_fact_extraction_for_source_ids(&handle,&["not-an-id".into()],NOW).is_err());
    assert!(coordinator.prepare_fact_extraction_for_source_ids(&handle,&[uuid::Uuid::new_v4().to_string()],NOW).is_err());
    let report=coordinator.prepare_fact_extraction_for_source_ids(&handle,std::slice::from_ref(&selected),NOW).unwrap().unwrap().run().unwrap();
    assert_eq!(report.scanned_sources,1);assert_eq!(report.completed_sources,1);assert_eq!(report.facts_filed,1);
    assert!(store.get_drawer(&selected).unwrap().unwrap().are_facts_extracted());
    assert!(!store.get_drawer(&unrelated).unwrap().unwrap().are_facts_extracted());
    assert_eq!(store.all_kg_facts().unwrap().len(),1);
    let completed=coordinator.prepare_fact_extraction_for_source_ids(&handle,&[selected],NOW+1).unwrap().unwrap().run().unwrap();
    assert_eq!(completed.scanned_sources,0);
}
