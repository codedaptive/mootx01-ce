// codechi:test rit
//! Inference pinned to the access policy it began under, across runs and rewound cursors.

use super::*;
use super::test_support::*;
use super::extractors::*;

/// Inference that spans runs is pinned to the access policy it began under: a
/// sensitivity raise between the run that inferred the fact's window and the
/// run that would publish restarts inference at byte zero (the partial-pass
/// bound carried over), so the fact is filed only after re-inference, under
/// the raised sensitivity.
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn sqlite_access_change_between_runs_restarts_inference_at_byte_zero() {
    use std::sync::atomic::Ordering;
    let root=ScratchDir::new("access-between-runs");
    let (mut a,ah,astore,_storage)=peer(&root.join("producer.sqlite"));
    let source=format!("{} {}",BIRTHDAYS[0].0,"é😀 Background material. ".repeat(40));
    let id=a.capture(&ah,CaptureFrame::new(&source,CaptureChannel::Typed,"facts",LatticeAnchor::udc("000"),"test","test-v1"),NOW).unwrap().id;
    let extractor=std::sync::Arc::new(WindowExtractor::new(usize::MAX));
    a.activate_fact_extractor(extractor.clone(),"access-between-runs",&ah).unwrap();
    let first=a.run_fact_extraction_batch(&ah,16,NOW).unwrap();
    assert_eq!((first.chunks_processed,first.facts_filed,extractor.fact_calls.load(Ordering::SeqCst)),(1,0,1));
    seed_checkpoint(&a,&ah,&id,|state| { state["partialPasses"]=1.into(); state["coordinationFirstOwedAt"]=1234.into(); });
    a.mutate_at(&ah,&id,MutationKind::CorrectSensitivity(locus_kit::adjectives::AdjectiveSensitivity::Elevated),None,NOW).unwrap();
    let second=a.run_fact_extraction_batch(&ah,16,NOW+1000).unwrap();
    assert_eq!((second.chunks_processed,second.facts_filed),(1,0),"no fact inferred under the old policy is published under the new one");
    assert_eq!(checkpoint_of(&a,&ah,&id)["coordinationFirstOwedAt"].as_i64(),Some(1234),"the restart keeps the source's first-owed time");
    assert_eq!(extractor.fact_calls.load(Ordering::SeqCst),2,"inference restarted at byte zero under the new policy");
    assert_eq!(checkpoint_of(&a,&ah,&id)["partialPasses"].as_u64(),Some(1),"the restart carries the partial-pass bound over");
    a.pay_duty_until_settled(&ah,crate::brain::duty_queue::DutyKind::FactExtraction,NOW+2000).unwrap();
    let facts=astore.kg_facts_for_drawer(&id).unwrap();
    assert_eq!(facts.len(),1);
    assert_eq!(facts[0].adjective_sensitivity(),locus_kit::adjectives::AdjectiveSensitivity::Elevated);
}

/// Output held with the cursor rewound (a typed partial-pass retry's shape)
/// stays pinned to the policy it was inferred under.
#[test]
fn sqlite_held_output_with_a_rewound_cursor_is_pinned() {
    use std::sync::atomic::Ordering;
    let root=ScratchDir::new("held-output");
    let (mut a,ah,astore,id,extractor)=two_window_source(&root,"held-output-pin",1);
    assert_eq!(a.run_fact_extraction_batch(&ah,16,NOW).unwrap().facts_filed,0);
    seed_checkpoint(&a,&ah,&id,|state| { state["nextStart"]=0.into(); state["nextStartUTF8Byte"]=0.into(); });
    a.mutate_at(&ah,&id,MutationKind::CorrectSensitivity(locus_kit::adjectives::AdjectiveSensitivity::Elevated),None,NOW).unwrap();
    a.pay_duty_until_settled(&ah,crate::brain::duty_queue::DutyKind::FactExtraction,NOW+1000).unwrap();
    assert!(extractor.fact_calls.load(Ordering::SeqCst)>=2);
    assert!(astore.kg_facts_for_drawer(&id).unwrap().is_empty(),"a candidate inferred under the old policy is never published under the new one");
}

/// An in-flight checkpoint without a pin restarts rather than adopting this
/// run's policy.
#[test]
fn sqlite_unpinned_in_flight_checkpoint_restarts() {
    use std::sync::atomic::Ordering;
    let root=ScratchDir::new("unpinned");
    let (a,ah,_astore,id,extractor)=two_window_source(&root,"unpinned-restart",usize::MAX);
    assert_eq!(a.run_fact_extraction_batch(&ah,16,NOW).unwrap().facts_filed,0);
    seed_checkpoint(&a,&ah,&id,|state| { let object=state.as_object_mut().unwrap(); object.remove("sourceAccess"); object.remove("sourceProvenance"); });
    let second=a.run_fact_extraction_batch(&ah,16,NOW+1000).unwrap();
    assert_eq!((second.facts_filed,second.chunks_processed),(0,1));
    assert_eq!(extractor.fact_calls.load(Ordering::SeqCst),2,"inference restarted at byte zero");
}

/// A pin restart keeps the source's backoff.
#[test]
fn sqlite_pin_restart_keeps_the_backoff() {
    use std::sync::atomic::Ordering;
    let root=ScratchDir::new("pin-backoff");
    let (a,ah,_astore,id,extractor)=two_window_source(&root,"pin-restart-backoff",usize::MAX);
    assert_eq!(a.run_fact_extraction_batch(&ah,16,NOW).unwrap().facts_filed,0);
    let later=(NOW as f64)/1000.0+10_000.0;
    seed_checkpoint(&a,&ah,&id,|state| state["nextAttemptAt"]=later.into());
    a.mutate_at(&ah,&id,MutationKind::CorrectSensitivity(locus_kit::adjectives::AdjectiveSensitivity::Elevated),None,NOW).unwrap();
    let second=a.run_fact_extraction_batch(&ah,16,NOW+1000).unwrap();
    assert_eq!((second.chunks_processed,second.facts_filed),(0,0));
    assert_eq!(extractor.fact_calls.load(Ordering::SeqCst),1,"a backed-off source is not re-inferred early");
}

/// A pin restart keeps another worker's lease.
#[test]
fn sqlite_pin_restart_keeps_the_lease() {
    use std::sync::atomic::Ordering;
    let root=ScratchDir::new("pin-lease");
    let (a,ah,_astore,id,extractor)=two_window_source(&root,"pin-restart-lease",usize::MAX);
    assert_eq!(a.run_fact_extraction_batch(&ah,16,NOW).unwrap().facts_filed,0);
    let held=(NOW as f64)/1000.0+10_000.0;
    seed_checkpoint(&a,&ah,&id,|state| { state["leaseUntil"]=held.into(); state["leaseToken"]="other-worker".into(); });
    a.mutate_at(&ah,&id,MutationKind::CorrectSensitivity(locus_kit::adjectives::AdjectiveSensitivity::Elevated),None,NOW).unwrap();
    let second=a.run_fact_extraction_batch(&ah,16,NOW+1000).unwrap();
    assert_eq!((second.chunks_processed,second.facts_filed),(0,0));
    assert_eq!(extractor.fact_calls.load(Ordering::SeqCst),1,"a leased source is not claimed from its holder");
    assert_eq!(checkpoint_of(&a,&ah,&id)["leaseToken"],"other-worker");
}
