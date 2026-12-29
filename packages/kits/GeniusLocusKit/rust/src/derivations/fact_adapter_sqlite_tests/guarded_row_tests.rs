// codechi:test rit
//! Untyped publication against the guarded source row: state moves during inference and
//! the guarded-row retry.

use super::*;
use super::test_support::*;
use super::extractors::*;

/// Untyped, through the duty: a source contested during inference publishes,
/// and its staged `facts-v1` artifact matches the stored rows bit for bit.
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn sqlite_untyped_contest_during_inference_stages_the_guarded_row() {
    let root=ScratchDir::new("untyped-contest");
    let (a,ah,astore,storage)=peer(&root.join("producer.sqlite"));
    let id=a.capture(&ah,CaptureFrame::new(BIRTHDAYS[0].0,CaptureChannel::Typed,"facts",LatticeAnchor::udc("000"),"test","test-v1"),NOW).unwrap().id;
    a.mutate_at(&ah,&id,MutationKind::Confirm,None,NOW).unwrap();
    let coordinator=std::sync::Arc::new(std::sync::Mutex::new(a));
    let extractor=std::sync::Arc::new(RegradingExtractor::new(&coordinator,&ah,&id,vec![MutationKind::Contest]));
    coordinator.lock().unwrap().activate_fact_extractor(extractor,"untyped-contest",&ah).unwrap();
    let work=coordinator.lock().unwrap().prepare_fact_extraction_batch(&ah,16,NOW).unwrap().unwrap();
    let report=work.run().unwrap();
    assert_eq!((report.facts_filed,report.refused_sources),(1,0));
    let stored=astore.kg_facts_for_drawer(&id).unwrap();assert_eq!(stored.len(),1);
    let current=astore.get_drawer(&id).unwrap().unwrap();
    assert_eq!(current.state(),locus_kit::adjectives::State::Contested);
    let estate_id=uuid::Uuid::from_bytes(ah.estate_uuid).to_string();
    let work=FactDerivationAdapter::work_key(&estate_id,&current);
    let derivations=DerivationStore::new(storage.clone());
    let result=derivations.accepted(&work).unwrap().unwrap();
    let policy=DerivationAcceptancePolicy::new(&work.task_id,&work.semantic_recipe_id,&work.catalog_id,&work.target_policy_revision,BTreeMap::from([(result.quality_profile_id.clone(),1)]));
    let snapshot=DerivationSourceSnapshot::new(work.source_revision.clone(),BIRTHDAYS[0].0,true,true);
    let validate=|_:&DerivationResult,_:&BTreeMap<String,Vec<u8>>,_:&DerivationSourceSnapshot| Ok(true);
    let prepared=derivations.prepare(&result.result_id,Some(&snapshot),&policy,Some(&validate)).unwrap().prepared.unwrap();
    let staged:serde_json::Value=serde_json::from_slice(&prepared.artifacts["facts-v1"]).unwrap();
    let fact=&staged.as_array().unwrap()[0];
    assert_eq!((fact["adjectiveBitmap"].as_i64().unwrap(),fact["provenanceBitmap"].as_i64().unwrap()),
        (stored[0].adjective_bitmap,stored[0].provenance_bitmap),"the artifact and the stored row agree bit for bit");
    assert_ne!(stored[0].provenance_bitmap,0);
}

#[test]
fn superseded_during_inference_publishes_from_state_cleared_bitmap() {
    use std::sync::atomic::Ordering;
    let root = ScratchDir::new("untyped-supersede");
    let (a, ah, store, _) = peer(&root.join("producer.sqlite"));
    let id = a.capture(&ah, CaptureFrame::new(BIRTHDAYS[0].0, CaptureChannel::Typed,
        "facts", LatticeAnchor::udc("000"), "test", "test-v1"), NOW).unwrap().id;
    let initial = store.get_drawer(&id).unwrap().unwrap();
    let coordinator = Arc::new(std::sync::Mutex::new(a));
    let extractor = Arc::new(RegradingExtractor::new(
        &coordinator, &ah, &id, vec![MutationKind::Supersede]));
    coordinator.lock().unwrap()
        .activate_fact_extractor(extractor.clone(), "supersede", &ah).unwrap();
    let work = coordinator.lock().unwrap()
        .prepare_fact_extraction_batch(&ah, 16, NOW).unwrap().unwrap();
    let report = work.run().unwrap();
    assert_eq!((report.completed_sources, report.facts_filed, report.refused_sources), (1, 1, 0));
    assert_eq!(extractor.target_calls.load(Ordering::SeqCst), 1);
    let current = store.get_drawer(&id).unwrap().unwrap();
    assert_eq!(current.state(), locus_kit::adjectives::State::Superseded);
    let facts = store.kg_facts_for_drawer(&id).unwrap();
    assert_eq!(facts.len(), 1);
    assert_eq!(facts[0].adjective_bitmap & !STATE_FIELD_MASK,
        current.adjective_bitmap & !STATE_FIELD_MASK);
    assert_eq!(initial.adjective_bitmap & !STATE_FIELD_MASK,
        current.adjective_bitmap & !STATE_FIELD_MASK);
}

/// A refused attempt: the closure set `verdict` and the store returned an error.
fn declined(verdict: &GuardTrace, seen: GuardVerdict) -> Result<Option<usize>, String> {
    verdict.set(seen); Err("derivation acceptance refused".into())
}

/// The guarded-row retry checks each re-read against the inference snapshot:
/// a re-grade between attempts is refused, an edit or a missing source skips,
/// a state field that keeps moving is refused after three attempts, a
/// state-only move re-stages from the fresh row, and an error the guard did
/// not cause is returned unchanged.
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn sqlite_guarded_row_retry_checks_the_re_read_against_the_inference_snapshot() {
    let root=ScratchDir::new("guarded-row");
    let (a,ah,astore,storage)=peer(&root.join("producer.sqlite"));
    let capture=|text:&str| { let id=a.capture(&ah,CaptureFrame::new(text,CaptureChannel::Typed,"facts",LatticeAnchor::udc("000"),"test","test-v1"),NOW).unwrap().id; astore.get_drawer(&id).unwrap().unwrap() };
    let estate=a.estate_for(&ah).unwrap();
    let derivations=DerivationStore::new(storage.clone());
    // A re-grade lands between the state-moved attempt and the re-read.
    let source=capture(BIRTHDAYS[0].0);let mut attempts=0;
    let outcome=FactDerivationAdapter::publishing_against_guarded_row(estate,&derivations,&source,None,|_,verdict| {
        attempts+=1;
        a.mutate_at(&ah,&source.id,MutationKind::CorrectSensitivity(locus_kit::adjectives::AdjectiveSensitivity::Elevated),None,NOW).unwrap();
        declined(verdict,GuardVerdict::StateMoved)
    });
    assert_eq!((outcome,attempts),(Err(FactDerivationAdapter::SOURCE_CHANGED_DURING_EXTRACTION.into()),1));
    // A content edit lands there instead: skipped.
    let source=capture(BIRTHDAYS[1].0);let mut attempts=0;
    let outcome=FactDerivationAdapter::publishing_against_guarded_row(estate,&derivations,&source,None,|_,verdict| {
        attempts+=1;
        storage.row_store().update("drawers",BTreeMap::from([("content".into(),TypedValue::Text("Ann's birthday is May 3rd.".into()))]),
            &StoragePredicate::Eq(Column::new("drawers","id"),TypedValue::Text(source.id.clone()))).unwrap();
        declined(verdict,GuardVerdict::StateMoved)
    });
    assert_eq!((outcome,attempts),(Ok(None),1));
    // The source is missing at the re-read: skipped.
    let mut missing=capture(BIRTHDAYS[2].0);missing.id=uuid::Uuid::new_v4().to_string();let mut attempts=0;
    let outcome=FactDerivationAdapter::publishing_against_guarded_row(estate,&derivations,&missing,None,|_,verdict| {attempts+=1;declined(verdict,GuardVerdict::StateMoved)});
    assert_eq!((outcome,attempts),(Ok(None),1));
    // The state field keeps moving: refused after three attempts.
    let source=capture("Eve's birthday is March 1st.");let mut attempts=0;
    let outcome=FactDerivationAdapter::publishing_against_guarded_row(estate,&derivations,&source,None,|_,verdict| {attempts+=1;declined(verdict,GuardVerdict::StateMoved)});
    assert_eq!((outcome,attempts),(Err(FactDerivationAdapter::SOURCE_CHANGED_DURING_EXTRACTION.into()),STATE_MOVE_ATTEMPTS));
    assert_eq!(STATE_MOVE_ATTEMPTS,3);
    // A state-only move: the second attempt runs on the fresh, contested row.
    let source=capture("Max's birthday is April 9th.");let mut seen=vec![];
    let outcome=FactDerivationAdapter::publishing_against_guarded_row(estate,&derivations,&source,None,|current,verdict| {
        seen.push(current.state());
        if seen.len()==1 { a.mutate_at(&ah,&source.id,MutationKind::Contest,None,NOW).unwrap(); return declined(verdict,GuardVerdict::StateMoved); }
        Ok(Some(7))
    });
    assert_eq!(outcome,Ok(Some(7)));
    assert_eq!(seen,vec![locus_kit::adjectives::State::Active,locus_kit::adjectives::State::Contested]);
    // An error the guard did not cause is returned unchanged.
    let outcome=FactDerivationAdapter::publishing_against_guarded_row(estate,&derivations,&source,None,|_,_| Err("unrelated".into()));
    assert_eq!(outcome,Err("unrelated".to_string()));
}
