// codechi:test rit
//! Per-source refusal of a source re-graded during inference: batch outcome, backoff and a
//! reset that loses its checkpoint race.

use super::*;
use super::test_support::*;
use super::extractors::*;

/// A source re-graded during inference is refused on its own: the duty counts
/// it, records `SOURCE_CHANGED_DURING_EXTRACTION` in its checkpoint and keeps
/// its debt, the other sources in the batch publish, and the next batch
/// re-runs inference on it.
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn sqlite_refused_source_is_a_per_source_outcome_not_a_batch_stop() {
    use std::sync::atomic::Ordering;
    let root=ScratchDir::new("refused-source");
    let (a,ah,astore,storage)=peer(&root.join("producer.sqlite"));
    let mut ids:Vec<String>=BIRTHDAYS.iter().map(|(text,_,_)| a.capture(&ah,CaptureFrame::new(*text,CaptureChannel::Typed,"facts",LatticeAnchor::udc("000"),"test","test-v1"),NOW).unwrap().id).collect();
    // The duty walks sources in id order; the middle one is re-graded.
    ids.sort();
    let coordinator=std::sync::Arc::new(std::sync::Mutex::new(a));
    let extractor=std::sync::Arc::new(RegradingExtractor::new(&coordinator,&ah,&ids[1],
        vec![MutationKind::CorrectTrust(locus_kit::adjectives::Trust::Derived)]));
    coordinator.lock().unwrap().activate_fact_extractor(extractor.clone(),"per-source-refusal",&ah).unwrap();
    // Prepare under the coordinator, run with it released (the product shape).
    let work=coordinator.lock().unwrap().prepare_fact_extraction_batch(&ah,16,NOW).unwrap().unwrap();
    let report=work.run().expect("a refused source never ends the batch");
    assert_eq!((report.refused_sources,report.facts_filed,report.completed_sources,report.failed_sources),(1,2,2,0));
    assert_eq!(astore.kg_facts_for_drawer(&ids[0]).unwrap().len(),1);
    assert_eq!(astore.kg_facts_for_drawer(&ids[2]).unwrap().len(),1);
    assert!(astore.kg_facts_for_drawer(&ids[1]).unwrap().is_empty());
    assert_eq!(astore.count_fact_extraction_debt().unwrap(),1,"the refused source still owes extraction");
    assert_eq!(unaccepted_fact_results(&storage,&ids[1]),0,"a refused publication leaves no staged result behind");
    let reasons:Vec<serde_json::Value>=coordinator.lock().unwrap().fact_checkpoints(&ah).unwrap()
        .payloads(&crate::brain::fact_extraction_workflow::stream()).unwrap().iter()
        .map(|payload|serde_json::from_slice(payload).unwrap()).collect();
    let middle=reasons.iter().find(|state|state["sourceId"]==ids[1].as_str()).expect("the refused source's checkpoint");
    assert_eq!(middle["reason"],FactDerivationAdapter::SOURCE_CHANGED_DURING_EXTRACTION);
    let calls_before_retry=extractor.target_calls.load(Ordering::SeqCst);
    let retry=coordinator.lock().unwrap().run_fact_extraction_batch(&ah,16,NOW+1).unwrap();
    assert_eq!((retry.facts_filed,retry.refused_sources),(1,0));
    assert_eq!(extractor.target_calls.load(Ordering::SeqCst),calls_before_retry+1,"the retry re-runs inference on the refused source");
    let fact=astore.kg_facts_for_drawer(&ids[1]).unwrap().pop().unwrap();
    assert_eq!(fact.trust(),locus_kit::adjectives::Trust::Derived);
    assert_eq!(astore.count_fact_extraction_debt().unwrap(),0);
    assert!(checkpoint(&coordinator,&ah,&ids[1]).get("sourceChangeRefusals").is_none(),"a successful publication clears the refusal count");
}

/// A source re-graded under every inference re-infers once on the next run,
/// then backs off.
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn sqlite_repeated_refusal_backs_off() {
    use std::sync::atomic::Ordering;
    use locus_kit::adjectives::Trust;
    let root=ScratchDir::new("refusal-backoff");
    let (a,ah,_astore,_storage)=peer(&root.join("producer.sqlite"));
    let id=a.capture(&ah,CaptureFrame::new(BIRTHDAYS[0].0,CaptureChannel::Typed,"facts",LatticeAnchor::udc("000"),"test","test-v1"),NOW).unwrap().id;
    let coordinator=std::sync::Arc::new(std::sync::Mutex::new(a));
    let extractor=std::sync::Arc::new(RegradingExtractor::new(&coordinator,&ah,&id,
        vec![MutationKind::CorrectTrust(Trust::Derived),MutationKind::CorrectTrust(Trust::Observed)]));
    coordinator.lock().unwrap().activate_fact_extractor(extractor.clone(),"refusal-backoff",&ah).unwrap();
    let run=|now:i64| { let work=coordinator.lock().unwrap().prepare_fact_extraction_batch(&ah,16,now).unwrap().unwrap(); work.run().unwrap() };
    assert_eq!(run(NOW).refused_sources,1);
    let first=checkpoint(&coordinator,&ah,&id);
    assert_eq!((first["sourceChangeRefusals"].as_u64(),first["nextAttemptAt"].as_f64()),(Some(1),Some(0.0)),"the first refusal re-infers on the next run");
    seed_partial_passes(&coordinator.lock().unwrap(),&ah,&id,1);
    assert_eq!(run(NOW+1000).refused_sources,1);
    let second=checkpoint(&coordinator,&ah,&id);
    assert_eq!(second["sourceChangeRefusals"].as_u64(),Some(2));
    assert!(second["nextAttemptAt"].as_f64().unwrap() > (NOW+1000) as f64 / 1000.0);
    let calls=extractor.target_calls.load(Ordering::SeqCst);
    assert_eq!(second["partialPasses"].as_u64(),Some(1),"a refusal carries the partial-pass bound over");
    let waiting=coordinator.lock().unwrap().prepare_fact_extraction_batch(&ah,16,NOW+2000).unwrap().map(|work|work.run().unwrap()).unwrap_or_default();
    assert_eq!((waiting.refused_sources,waiting.facts_filed),(0,0));
    assert_eq!(extractor.target_calls.load(Ordering::SeqCst),calls,"a backed-off source is not re-inferred");
}

/// A refusal reset that loses its checkpoint race leaves the other writer's
/// state and counts the source skipped.
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn sqlite_refusal_reset_losing_the_race_counts_skipped() {
    let root=ScratchDir::new("refusal-race");
    let (a,ah,_astore,_storage)=peer(&root.join("producer.sqlite"));
    let id=a.capture(&ah,CaptureFrame::new(BIRTHDAYS[0].0,CaptureChannel::Typed,"facts",LatticeAnchor::udc("000"),"test","test-v1"),NOW).unwrap().id;
    let coordinator=std::sync::Arc::new(std::sync::Mutex::new(a));
    let extractor=std::sync::Arc::new(RegradingExtractor::new(&coordinator,&ah,&id,
        vec![MutationKind::CorrectTrust(locus_kit::adjectives::Trust::Derived)]));
    coordinator.lock().unwrap().activate_fact_extractor(extractor,"refusal-race",&ah).unwrap();
    let checkpoints=coordinator.lock().unwrap().fact_checkpoints(&ah).unwrap();
    let mut work=coordinator.lock().unwrap().prepare_fact_extraction_batch(&ah,16,NOW).unwrap().unwrap();
    // Another writer moves the checkpoint just before the refusal reset.
    work.before_refusal_reset=Some(Box::new(move |source_id: &str| {
        let stream=crate::brain::fact_extraction_workflow::stream();
        let payload=checkpoints.payloads(&stream).unwrap().into_iter()
            .find(|payload| serde_json::from_slice::<serde_json::Value>(payload).unwrap()["sourceId"]==source_id).unwrap();
        let mut state:serde_json::Value=serde_json::from_slice(&payload).unwrap();
        state["reason"]="moved by another writer".into();
        assert!(checkpoints.compare_and_swap(&crate::brain::fact_extraction_workflow::work_id(source_id),&stream,Some(&payload),
            &serde_json::to_vec(&state).unwrap(),queuekit::HLC {physical_time:0,logical_count:0,node_id:0}).unwrap());
    }));
    let report=work.run().unwrap();
    assert_eq!((report.refused_sources,report.skipped_sources,report.facts_filed),(0,1,0));
    assert_eq!(checkpoint(&coordinator,&ah,&id)["reason"],"moved by another writer","the other writer's checkpoint stands");
}
