// codechi:test rit
//! Restarts never take over a source another worker holds.

use super::*;
use super::test_support::*;
use super::extractors::*;

/// The occupation template under library `digest`, over two 700-character
/// windows, counting the answers that carry the fact. Twin of the extractor in
/// `tests/template_checkpoint_relibrary_tests.rs`.
fn relibrary_extractor(digest: &str, calls: std::sync::Arc<std::sync::atomic::AtomicUsize>) -> std::sync::Arc<fact_extraction_kit_providers::SelectedTinyFactExtractor> {
    occupation_extractor(digest, move |prompt: &str, _: &fact_extraction_kit::FactWorkBudget| Ok(if prompt.contains("Acme") {
        calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        r#"{"occupation":[{"subject":"Jane","value":"engineer","qualifier":"Acme"}]}"#
    } else {
        r#"{"occupation":[]}"#
    }.to_string()))
}

/// A template-library swap does not take over a source another worker holds.
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn sqlite_template_library_swap_keeps_another_workers_lease() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let root=ScratchDir::new("relibrary-lease");
    let (mut a,ah,_astore,_storage)=peer(&root.join("producer.sqlite"));
    let id=a.capture(&ah,CaptureFrame::new(format!("Jane is an engineer at Acme.{}"," Trailing filler content.".repeat(40)),
        CaptureChannel::Typed,"facts",LatticeAnchor::udc("000"),"test","test-v1"),NOW).unwrap().id;
    let (first_calls,second_calls)=(std::sync::Arc::new(AtomicUsize::new(0)),std::sync::Arc::new(AtomicUsize::new(0)));
    a.activate_fact_extractor(relibrary_extractor("lib-a",first_calls.clone()),"relibrary",&ah).unwrap();
    assert_eq!(a.run_fact_extraction_batch(&ah,16,NOW).unwrap().chunks_processed,1);
    let held=(NOW as f64)/1000.0+10_000.0;
    seed_checkpoint(&a,&ah,&id,|state| { state["leaseUntil"]=held.into(); state["leaseToken"]="other-worker".into(); });
    a.activate_fact_extractor(relibrary_extractor("lib-b",second_calls.clone()),"relibrary",&ah).unwrap();
    let second=a.run_fact_extraction_batch(&ah,16,NOW+1000).unwrap();
    assert_eq!((second.chunks_processed,second.facts_filed),(0,0));
    assert_eq!(second_calls.load(Ordering::SeqCst),0,"the restart under lib-b waits for the holder's lease");
    assert_eq!(checkpoint_of(&a,&ah,&id)["leaseToken"],"other-worker");
}

/// A restart for any cause does not take over a source another worker holds:
/// a content edit, a recipe change, a typed-mode flip, a filtered-negative
/// re-run and a qualification change (the template-library swap and the
/// access pin have their own tests; a refusal resets inside the worker that
/// holds the source).
#[test]
fn sqlite_a_restart_for_any_cause_keeps_another_workers_lease() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let mut took_over=Vec::new();
    for cause in ["contentEdit","recipeChange","typedModeFlip","filteredNegative","qualificationChange"] {
        let root=ScratchDir::new(&format!("lease-{cause}"));
        let (mut a,ah,_astore,storage)=peer(&root.join("producer.sqlite"));
        // The source is the text `two_window_source` files (or the occupation source for a
        // qualification change), filed through LocusKit's capture directly rather than the
        // coordinator's verb. The verb adds the SSC-facts write, which the fact batch never
        // reads; over this text of about 1,000 characters it cost 5-7 s per cause in a debug
        // build, plus a one-time bundled FDC load on the first (27 s measured).
        let text=if cause=="qualificationChange" {
            format!("Jane is an engineer at Acme.{}"," Trailing filler content.".repeat(40))
        } else {
            format!("{} {}",BIRTHDAYS[0].0,"é😀 Background material. ".repeat(40))
        };
        let id=a.estate_for(&ah).unwrap().capture(CaptureFrame::new(&text,CaptureChannel::Typed,"facts",
            LatticeAnchor::udc("000"),"test","test-v1"),NOW).unwrap().id;
        if cause=="qualificationChange" {
            a.activate_fact_extractor(relibrary_extractor("lib-a",Arc::new(AtomicUsize::new(0))),"lease-typed",&ah).unwrap();
        } else {
            a.activate_fact_extractor(Arc::new(WindowExtractor::new(usize::MAX)),&format!("lease-{cause}"),&ah).unwrap();
        }
        assert_eq!(a.run_fact_extraction_batch(&ah,16,NOW).unwrap().chunks_processed,1,"{cause}");
        let held=(NOW as f64)/1000.0+10_000.0;
        seed_checkpoint(&a,&ah,&id,|state| {
            state["leaseUntil"]=held.into(); state["leaseToken"]="other-worker".into();
            if cause=="filteredNegative" { state["outcome"]="filteredNegative".into(); }
            if cause=="qualificationChange" { state["typed"]["qualifiedExcludedShapes"]=serde_json::json!({"shape":["excluded"]}); }
        });
        let later=Arc::new(WindowExtractor::new(usize::MAX));
        match cause {
            "contentEdit" => { storage.row_store().update("drawers",BTreeMap::from([("content".into(),TypedValue::Text(format!("{} Edited.",
                a.estate_for(&ah).unwrap().get_drawer(&id).unwrap().unwrap().content)))]),
                &StoragePredicate::Eq(Column::new("drawers","id"),TypedValue::Text(id.clone()))).unwrap(); }
            "recipeChange" => { a.activate_fact_extractor(later.clone(),"other-recipe",&ah).unwrap(); }
            "typedModeFlip" => { a.activate_fact_extractor(relibrary_extractor("lib-a",Arc::new(AtomicUsize::new(0))),"lease-typed",&ah).unwrap(); }
            _ => {}
        }
        let second=a.run_fact_extraction_batch(&ah,16,NOW+1000).unwrap();
        // Every cause is checked before the test fails, so each one's result shows.
        if (second.chunks_processed,second.facts_filed)!=(0,0) || later.fact_calls.load(Ordering::SeqCst)!=0
            || checkpoint_of(&a,&ah,&id)["leaseToken"]!="other-worker" {
            took_over.push(cause);
        }
    }
    assert!(took_over.is_empty(),"restarts that took over another worker's lease: {took_over:?}");
}
