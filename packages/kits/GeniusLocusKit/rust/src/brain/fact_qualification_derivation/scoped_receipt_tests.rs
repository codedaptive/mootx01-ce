// codechi:test rit
// brain/fact_qualification_derivation/scoped_receipt_tests.rs — the acceptance
// cursor's laps, rewinds and waits over a scoped qualification receipt.
use std::collections::BTreeMap;
use persistence_kit::{Column, StoragePredicate as P, TypedValue as V};
use crate::derivations::{DerivationDisposition, DerivationStore};
use crate::derivation_receiver::{validate_qualification_exclusions, QualificationProof::Valid};

use super::scoped_receipt_test_support::{citing_fact, receiving};

/// The acceptance cursor laps: the pass after the last row finds nothing
/// and starts the next pass at the first row, so a refused row is checked
/// again on the next lap.
#[test]
fn acceptance_cursor_laps_so_a_refused_row_is_checked_again() {
    let r=receiving();
    let refusing=crate::derivation_receiver::DerivationReceiverPolicies::new(vec![],vec![]);
    let first=r.coordinator.reconcile_derived_artifacts(&r.handle,64,2000,&refusing).unwrap();
    assert!(first.refused>=1 && first.accepted==0);
    assert_eq!(r.coordinator.reconcile_derived_artifacts(&r.handle,64,2000,&r.policies).unwrap().scanned,0);
    assert!(r.coordinator.reconcile_derived_artifacts(&r.handle,64,2000,&r.policies).unwrap().accepted>=1);
    assert_eq!(DerivationStore::new(r.storage.clone()).accepted(&r.receipt.work_key).unwrap().unwrap().result_id,r.receipt.result_id);
}

/// A cited receipt whose stored row no longer matches its identity (the
/// row's result digest is rewritten) is invalid when a fact result cites
/// it, and it is never read as a valid receipt.
#[test]
// slow: the qualification source capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn a_cited_receipt_whose_row_does_not_match_its_identity_is_invalid() {
    use crate::derivation_receiver::ReceiveError;
    let r=receiving();
    let (fact,policies)=citing_fact(&r,false);
    let n=r.source.content.len();
    assert!(r.coordinator.reconcile_derived_artifacts(&r.handle,64,2000,&policies).unwrap().accepted>=1);
    assert_eq!(validate_qualification_exclusions(&fact,r.storage.row_store().as_ref(),n,Some(&policies)).unwrap(),Valid);
    assert_eq!(r.storage.row_store().update("derivation_results",
        BTreeMap::from([("result_digest".to_string(),V::Text("0".repeat(64)))]),
        &P::Eq(Column::new("derivation_results","id"),V::Text(r.receipt.result_id.clone()))).unwrap(),1);
    let checked=validate_qualification_exclusions(&fact,r.storage.row_store().as_ref(),n,Some(&policies));
    assert!(matches!(checked,Err(ReceiveError::Invalid(_))),"{checked:?}");
}

/// A corrupt acceptance pointer (its result digest does not match the
/// result it names) makes that row invalid: the pass counts it and moves
/// on, so the cursor passes the row.
#[test]
// slow: the qualification source capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn a_corrupt_acceptance_pointer_is_counted_invalid_and_the_cursor_passes_it() {
    let r=receiving();
    assert!(r.coordinator.reconcile_derived_artifacts(&r.handle,64,2000,&r.policies).unwrap().accepted>=1);
    let pointer=P::Eq(Column::new("derivation_acceptance","work_key_digest"),V::Text(r.digest.clone()));
    assert_eq!(r.storage.row_store().update("derivation_acceptance",
        BTreeMap::from([("result_digest".to_string(),V::Text("0".repeat(64)))]),&pointer).unwrap(),1);
    assert!(DerivationStore::new(r.storage.clone()).accepted(&r.receipt.work_key).is_err(),"the pointer is corrupt");
    assert!(r.coordinator.rewind_derivation_acceptance(&r.handle).unwrap());
    let pass=r.coordinator.reconcile_derived_artifacts(&r.handle,64,2000,&r.policies)
        .expect("a corrupt pointer does not fail the pass");
    assert_eq!(pass.invalid,1);
    assert!(pass.scanned>=1);
    assert_eq!(r.coordinator.reconcile_derived_artifacts(&r.handle,64,2000,&r.policies).unwrap().scanned,0,
        "the cursor moved past the row");
}

/// The upgrade rewind: a row refused under the old rules is checked again
/// on the first pass after it and accepted; a second rewind and pass change
/// nothing.
#[test]
// slow: the qualification source capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn upgrade_rewind_rechecks_refused_rows_and_a_second_run_changes_nothing() {
    let r=receiving();
    let refusing=crate::derivation_receiver::DerivationReceiverPolicies::new(vec![],vec![]);
    let refused=r.coordinator.reconcile_derived_artifacts(&r.handle,64,2000,&refusing).unwrap();
    assert!(refused.refused>=1 && refused.accepted==0);
    assert!(r.coordinator.rewind_derivation_acceptance(&r.handle).unwrap(),"a cursor was there to remove");
    let rechecked=r.coordinator.reconcile_derived_artifacts(&r.handle,64,2000,&r.policies).unwrap();
    assert!(rechecked.accepted>=1);
    let store=DerivationStore::new(r.storage.clone());
    assert_eq!(store.accepted(&r.receipt.work_key).unwrap().unwrap().result_id,r.receipt.result_id);
    let pointers=r.storage.row_store().query("derivation_acceptance",None,&[],None,None).unwrap().len();
    r.coordinator.rewind_derivation_acceptance(&r.handle).unwrap();
    let again=r.coordinator.reconcile_derived_artifacts(&r.handle,64,2000,&r.policies).unwrap();
    assert!(again.accepted==0 && again.refused==0 && again.retained==rechecked.accepted);
    assert_eq!(r.storage.row_store().query("derivation_acceptance",None,&[],None,None).unwrap().len(),pointers);
    assert_eq!(store.accepted(&r.receipt.work_key).unwrap().unwrap().result_id,r.receipt.result_id);
}

/// A fact result that sorts before the receipt it cites waits on the first
/// pass (never refused), and the lap's re-check accepts it once the receipt
/// is accepted.
#[test]
// slow: the qualification source capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn a_fact_result_sorting_before_its_receipt_waits_then_is_accepted() {
    let r=receiving();
    let (fact,policies)=citing_fact(&r,true);
    let store=DerivationStore::new(r.storage.clone());
    let first=r.coordinator.reconcile_derived_artifacts(&r.handle,64,2000,&policies).unwrap();
    assert!(first.waiting==1 && first.refused==0 && first.accepted>=1,"{first:?}");
    assert!(store.accepted(&r.receipt.work_key).unwrap().is_some());
    assert!(store.accepted(&fact.work_key).unwrap().is_none());
    assert_eq!(r.coordinator.reconcile_derived_artifacts(&r.handle,64,2000,&policies).unwrap().scanned,0);
    let lap=r.coordinator.reconcile_derived_artifacts(&r.handle,64,2000,&policies).unwrap();
    assert!(lap.accepted==1 && lap.waiting==0,"{lap:?}");
    assert_eq!(store.accepted(&fact.work_key).unwrap().unwrap().result_id,fact.result_id);
}

/// A cited receipt that never arrives: the result waits on every lap (no
/// expiry; one check per lap, at most `limit` rows per pass) and is never
/// refused on that ground.
#[test]
// slow: the qualification source capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn a_fact_result_whose_receipt_never_arrives_waits_every_lap() {
    let r=receiving();
    let (fact,policies)=citing_fact(&r,false);
    // The receipt never arrived: remove its row as well as its pointer.
    r.storage.row_store().delete("derivation_results",&P::Eq(Column::new("derivation_results","id"),V::Text(r.receipt.result_id.clone()))).unwrap();
    let day=86_400_000;
    for lap in 0..3 {
        let pass=r.coordinator.reconcile_derived_artifacts(&r.handle,64,2000+lap*day,&policies).unwrap();
        assert!(pass.scanned==1 && pass.waiting==1 && pass.refused==0,"lap {lap}: {pass:?}");
        assert_eq!(r.coordinator.reconcile_derived_artifacts(&r.handle,64,2000+lap*day,&policies).unwrap().scanned,0);
    }
    assert!(DerivationStore::new(r.storage.clone()).accepted(&fact.work_key).unwrap().is_none());
    assert_eq!(r.coordinator.accept_transferred_derivation(&r.handle,&fact.result_id,&policies,2000).unwrap(),DerivationDisposition::Waiting);
}
