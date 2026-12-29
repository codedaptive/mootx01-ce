// codechi:test rit
//! Recipe-switch selection and discard of unaccepted staged results, with their retry.
//! Over 150 lines: the tests of recipe-switch selection and discard of unaccepted staged results; the conversion splits a test file only past 300 lines.

use super::*;
use super::test_support::*;
use super::extractors::*;

/// The failed-discard records waiting for the duty's retry.
fn undiscarded_records(coordinator: &EstateCoordinator, handle: &EstateHandle) -> Vec<String> {
    coordinator.fact_checkpoints(handle).unwrap().payloads(&crate::brain::fact_extraction_workflow::undiscarded_stream()).unwrap()
        .into_iter().map(|payload| String::from_utf8(payload).unwrap()).collect()
}

/// The drain's re-extraction under a new recipe is selected on every source,
/// whichever result identity is lower, and replaying that recipe leaves the
/// pointer where it is. Eight sources, so a selection by result ID alone would
/// pass by chance once in 256 runs.
#[test]
fn sqlite_drain_recipe_switch_selects_the_active_recipe_on_every_source() {
    let root=ScratchDir::new("recipe-switch");
    let (a,ah,astore,storage)=peer(&root.join("producer.sqlite"));
    let spec=FactExtractorModelSpec {provider_id:"controlled".into(),model_id:"untyped".into(),model_version:"1".into(),schema_version:"kgfact-extraction-v1".into(),extractor_kind:FactExtractorKind::SpecializedModel,maximum_input_characters:1024,maximum_facts_per_source:8};
    let estate_id=uuid::Uuid::from_bytes(ah.estate_uuid).to_string();let derivations=DerivationStore::new(storage.clone());
    // The registry's active recipe, as `activate_fact_extractor` leaves it.
    let activate=|recipe:&str| {
        let registry=FactExtractorModelStore::new(storage.clone());
        registry.upsert_preserving_completed(&FactExtractorModelRow::new(recipe.into(),spec.provider_id.clone(),spec.model_id.clone(),spec.model_version.clone(),spec.schema_version.clone(),"specializedModel".into(),1024,8,true),true).unwrap();
        registry.activate_preserving_completed(recipe,true).unwrap();
    };
    for index in 0..8 {
        // Recipe selection uses the source revision and registry, not intake enrichment.
        let source=a.estate_for(&ah).unwrap().capture(CaptureFrame::new(format!("A friendly hello number {index}."),CaptureChannel::Typed,"facts",LatticeAnchor::udc("000"),"test","test-v1"),NOW).unwrap();
        let source=astore.get_drawer(&source.id).unwrap().unwrap();
        let work=FactDerivationAdapter::work_key(&estate_id,&source);
        activate("first-recipe");
        assert_eq!(FactDerivationAdapter::publish_with_profile(&estate_id,&source,"first-recipe",&spec,&[],a.estate_for(&ah).unwrap(),&derivations,NOW,None,None).unwrap(),Some(0));
        activate("second-recipe");
        FactDerivationAdapter::publish_with_profile(&estate_id,&source,"second-recipe",&spec,&[],a.estate_for(&ah).unwrap(),&derivations,NOW+1000,None,None).unwrap();
        let selected=derivations.accepted(&work).unwrap().unwrap();
        assert_eq!(selected.provider_recipe_id,"second-recipe","source {index}: the active recipe's result is selected");
        FactDerivationAdapter::publish_with_profile(&estate_id,&source,"second-recipe",&spec,&[],a.estate_for(&ah).unwrap(),&derivations,NOW+2000,None,None).unwrap();
        assert_eq!(derivations.accepted(&work).unwrap().unwrap().result_id,selected.result_id,"source {index}: the replay changes nothing");
        // The superseded first-recipe result stays as history; the retained
        // replay is discarded.
        assert_eq!(unaccepted_fact_results(&storage,&source.id),1,"source {index}: the replay leaves no staged result");
    }
}

/// A publication that loses the selection leaves no staged result.
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn sqlite_out_selected_publication_leaves_no_staged_result() {
    let root=ScratchDir::new("out-selected");
    let (a,ah,astore,storage)=peer(&root.join("producer.sqlite"));
    let source=a.capture(&ah,CaptureFrame::new("A friendly hello.",CaptureChannel::Typed,"facts",LatticeAnchor::udc("000"),"test","test-v1"),NOW).unwrap();
    let source=astore.get_drawer(&source.id).unwrap().unwrap();
    let spec=FactExtractorModelSpec {provider_id:"controlled".into(),model_id:"untyped".into(),model_version:"1".into(),schema_version:"kgfact-extraction-v1".into(),extractor_kind:FactExtractorKind::SpecializedModel,maximum_input_characters:1024,maximum_facts_per_source:8};
    FactExtractorModelStore::new(storage.clone()).upsert_preserving_completed(&FactExtractorModelRow::new("out-selected".into(),spec.provider_id.clone(),spec.model_id.clone(),spec.model_version.clone(),spec.schema_version.clone(),"specializedModel".into(),1024,8,true),true).unwrap();
    let estate_id=uuid::Uuid::from_bytes(ah.estate_uuid).to_string();let derivations=DerivationStore::new(storage.clone());
    let strong=crate::preferred_worker::QualifiedWorkerProfile {task_id:FactDerivationAdapter::TASK_ID.into(),language:"en".into(),
        shape_ids:[FactDerivationAdapter::SHAPE_ID.into()].into(),package_id:format!("{}@{}",spec.model_id,spec.model_version),
        provider_recipe_id:"out-selected".into(),contract_version:1,quality_profile_id:"strong".into(),rank:5};
    assert_eq!(FactDerivationAdapter::publish_with_profile(&estate_id,&source,"out-selected",&spec,&[],a.estate_for(&ah).unwrap(),&derivations,NOW,Some(&strong),None).unwrap(),Some(0));
    assert_eq!(unaccepted_fact_results(&storage,&source.id),0);
    // A lower-ranked publication of the same work loses the selection.
    assert_eq!(FactDerivationAdapter::publish_with_profile(&estate_id,&source,"out-selected",&spec,&[],a.estate_for(&ah).unwrap(),&derivations,NOW+1000,None,None).unwrap(),Some(0));
    assert_eq!(unaccepted_fact_results(&storage,&source.id),0,"the out-selected result is discarded");
    assert_eq!(derivations.accepted(&FactDerivationAdapter::work_key(&estate_id,&source)).unwrap().unwrap().quality_profile_id,"strong");
}

/// A typed source whose publication was refused (a trust re-grade during
/// inference) and discarded still reports partial coverage: the publishing
/// chunk left its attempt record, which no discard removes.
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn sqlite_refused_and_discarded_publication_keeps_partial_coverage() {
    use std::sync::atomic::{AtomicBool, Ordering};
    let root=ScratchDir::new("refused-coverage");
    let (a,ah,_astore,storage)=peer(&root.join("producer.sqlite"));
    let text="Jane is an engineer at Acme.";
    let id=a.capture(&ah,CaptureFrame::new(text,CaptureChannel::Typed,"facts",LatticeAnchor::udc("000"),"test","test-v1"),NOW).unwrap().id;
    let coordinator=Arc::new(std::sync::Mutex::new(a));
    // The first model call re-grades the source's trust: a change that lands
    // between inference and publication.
    let (weak,handle,target,changed)=(Arc::downgrade(&coordinator),ah,id.clone(),AtomicBool::new(false));
    let extractor=occupation_extractor("lib-a",move |_: &str, _: &fact_extraction_kit::FactWorkBudget| {
        if !changed.swap(true,Ordering::SeqCst) {
            weak.upgrade().expect("the test's coordinator outlives the batch").lock().unwrap()
                .mutate_at(&handle,&target,MutationKind::CorrectTrust(locus_kit::adjectives::Trust::Derived),None,NOW).expect("change during inference");
        }
        Ok(r#"{"occupation":[{"subject":"Jane","value":"engineer","qualifier":"Acme"}]}"#.to_string())
    });
    coordinator.lock().unwrap().activate_fact_extractor(extractor,"typed-refusal",&ah).unwrap();
    let work=coordinator.lock().unwrap().prepare_fact_extraction_batch(&ah,16,NOW).unwrap().unwrap();
    assert_eq!(work.run().unwrap().refused_sources,1);
    assert_eq!(unaccepted_fact_results(&storage,&id),0,"the publication was discarded");
    assert!(attempt_records(&storage,&id).iter().any(|record| record.coverage.covered_ranges_by_shape.values()
        .any(|ranges| ranges.iter().any(|range| range.end==text.len() as i64))),
        "the publishing chunk left its attempt record, covering the whole source");
    let mut works_at=query(&id);works_at.predicate_ids=vec!["works_at".into()];
    let coverage=coordinator.lock().unwrap().fact_query_coverage(&ah,&works_at).unwrap();
    assert_eq!((coverage.partial,coverage.deferred,coverage.legacy_unknown,coverage.complete),(1,0,0,false));
}

/// The discard test seam's failure.
fn failing_discard() -> crate::derivations::DiscardFault {
    Arc::new(|_: &str| Err(crate::derivations::DerivationStoreError::Invalid("discard fault".into())))
}

/// A staged result whose discard failed is removed by the next duty run, and
/// the retry never touches an attempt record.
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn sqlite_failed_discard_is_retried_on_the_next_run() {
    let root=ScratchDir::new("failed-discard");
    let (mut a,ah,astore,storage)=peer(&root.join("producer.sqlite"));
    let source=a.capture(&ah,CaptureFrame::new("A friendly hello.",CaptureChannel::Typed,"facts",LatticeAnchor::udc("000"),"test","test-v1"),NOW).unwrap();
    let source=astore.get_drawer(&source.id).unwrap().unwrap();
    let empty=Arc::new(WindowExtractor::new(0));
    a.activate_fact_extractor(empty.clone(),"strong-recipe",&ah).unwrap();
    let recipe=a.fact_extractor_recipe_ids[&ah].clone();
    let spec=empty.spec().clone();
    let estate_id=uuid::Uuid::from_bytes(ah.estate_uuid).to_string();let derivations=DerivationStore::new(storage.clone());
    let strong=crate::preferred_worker::QualifiedWorkerProfile {task_id:FactDerivationAdapter::TASK_ID.into(),language:"en".into(),
        shape_ids:[FactDerivationAdapter::SHAPE_ID.into()].into(),package_id:format!("{}@{}",spec.model_id,spec.model_version),
        provider_recipe_id:recipe.clone(),contract_version:1,quality_profile_id:"strong".into(),rank:5};
    assert_eq!(FactDerivationAdapter::publish_with_profile(&estate_id,&source,&recipe,&spec,&[],a.estate_for(&ah).unwrap(),&derivations,NOW,Some(&strong),None).unwrap(),Some(0));
    // A new recipe re-owes the source; the duty's rank-1 publication of the
    // same work loses the selection, and its discard fails.
    a.activate_fact_extractor(empty,"weak-recipe",&ah).unwrap();
    let mut work=a.prepare_fact_extraction_batch(&ah,1,NOW+1000).unwrap().unwrap();
    work.set_discard_fault(failing_discard());
    work.run().unwrap();
    assert_eq!(unaccepted_fact_results(&storage,&source.id),1,"the failed discard left the row");
    assert_eq!(undiscarded_records(&a,&ah).len(),1);
    let attempts:BTreeSet<String>=attempt_records(&storage,&source.id).into_iter().map(|r| r.result_id).collect();
    assert!(!attempts.is_empty());
    a.run_fact_extraction_batch(&ah,1,NOW+2000).unwrap();
    assert_eq!(unaccepted_fact_results(&storage,&source.id),0,"the next run's retry removed it");
    assert!(undiscarded_records(&a,&ah).is_empty());
    let after:BTreeSet<String>=attempt_records(&storage,&source.id).into_iter().map(|r| r.result_id).collect();
    assert!(after.is_superset(&attempts),"the retry never touches an attempt record");
    assert_eq!(derivations.accepted(&FactDerivationAdapter::work_key(&estate_id,&source)).unwrap().unwrap().quality_profile_id,"strong");
}

/// The retry keeps an accepted result, and the record goes.
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn sqlite_discard_retry_keeps_the_accepted_result() {
    let root=ScratchDir::new("failed-discard-accepted");
    let (mut a,ah,astore,storage)=peer(&root.join("producer.sqlite"));
    let source=a.capture(&ah,CaptureFrame::new("A friendly hello.",CaptureChannel::Typed,"facts",LatticeAnchor::udc("000"),"test","test-v1"),NOW).unwrap();
    let source=astore.get_drawer(&source.id).unwrap().unwrap();
    a.activate_fact_extractor(Arc::new(WindowExtractor::new(0)),"accepted-recipe",&ah).unwrap();
    let mut work=a.prepare_fact_extraction_batch(&ah,1,NOW).unwrap().unwrap();
    work.set_discard_fault(failing_discard());
    work.run().unwrap();
    let estate_id=uuid::Uuid::from_bytes(ah.estate_uuid).to_string();let derivations=DerivationStore::new(storage.clone());
    let work_key=FactDerivationAdapter::work_key(&estate_id,&source);
    let accepted=derivations.accepted(&work_key).unwrap().unwrap();
    assert_eq!(undiscarded_records(&a,&ah),vec![accepted.result_id.clone()],"the failed discard of the accepted result was recorded");
    let before:BTreeSet<String>=fact_results(&storage,&source.id).into_iter().map(|r| r.result_id).collect();
    a.run_fact_extraction_batch(&ah,1,NOW+1000).unwrap();
    assert!(undiscarded_records(&a,&ah).is_empty());
    assert_eq!(derivations.accepted(&work_key).unwrap().unwrap().result_id,accepted.result_id,"an accepted result is never touched");
    let after:BTreeSet<String>=fact_results(&storage,&source.id).into_iter().map(|r| r.result_id).collect();
    assert!(after.is_superset(&before));
}
