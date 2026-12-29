// codechi:test rit
use super::*;
use super::test_support::*;

#[test]
fn cascade_implicit_pending_rolls_back() { run_backends(|sqlite| {
 let f = fixture(sqlite,false); let lineage=Uuid::new_v4();
 let old=f.estate.capture(frame("pending predecessor",Some(lineage)),NOW).unwrap(); set_state(&f,&old,State::Pending);
 rollback_refused_supersede(&f,State::Pending,"illegal state transition: pending --supersede-->",|| f.estate.capture(frame("refused successor",Some(lineage)),NOW+1000).map(|_|()));
}); }
#[test]
fn cascade_refused_flip_rolls_back() { run_backends(|sqlite| {
 let f=fixture(sqlite,true); let lineage=Uuid::new_v4();
 f.estate.capture(frame("active predecessor",Some(lineage)),NOW).unwrap();
 let before = snapshot(&f);
 let error = f.estate.capture(frame("refused flip successor",Some(lineage)),NOW+1000)
     .expect_err("the predecessor supersede audit append must refuse");
 assert_eq!(error, LocusKitError::Storage(StorageError::BackendUnavailable { reason: REASON.into() }));
 assert_eq!(snapshot(&f), before, "the failed predecessor flip must roll back every source write");
}); }
#[test]
fn capture_batch_implicit_pending_rolls_back(){run_backends(|s|{
 let f=fixture(s,false);let old=f.estate.capture(frame("batch pending",Some(Uuid::new_v4())),NOW).unwrap();set_state(&f,&old,State::Pending);
 rollback_refused_supersede(&f,State::Pending,"illegal state transition: pending --supersede-->",|| f.estate.capture_batch(vec![frame("earlier item",None),frame("pending successor",Some(old.lineage_id))],NOW+1000).map(|_|()));
});}
#[test]
fn capture_implicit_accepted_remains_skipped(){run_backends(|s|{
 let f=fixture(s,false);let old=f.estate.capture(frame("accepted predecessor",Some(Uuid::new_v4())),NOW).unwrap();set_state(&f,&old,State::Accepted);
 let before=f.estate.get_drawer(&old.id).unwrap().unwrap();let events=format!("{:?}",f.estate.store.audit_events_for_row(&old.id).unwrap());
 let successor=f.estate.capture(frame("independent accepted-lineage capture",Some(old.lineage_id)),NOW+1000).unwrap();
 assert_eq!(successor.lineage_id,old.lineage_id);assert_eq!(f.estate.get_drawer(&old.id).unwrap().unwrap(),before);
 assert!(f.estate.all_tunnels().unwrap().is_empty());assert_eq!(format!("{:?}",f.estate.store.audit_events_for_row(&old.id).unwrap()),events);
});}
/// Control: a direct `mutate_state` from pending to superseded stays `InvalidContent`.
/// Only the supersede cascade's predecessor flip is re-typed as a `DisciplineViolation`.
#[test]
fn direct_mutate_pending_supersede_stays_invalid_content(){run_backends(|sqlite|{
 let f=fixture(sqlite,false);
 let d=f.estate.capture(frame("direct pending drawer",Some(Uuid::new_v4())),NOW).unwrap(); set_state(&f,&d,State::Pending);
 let before=snapshot(&f);
 let error=f.estate.store.mutate_state(&d.id,State::Superseded,RowVerb::Supersede,"cascade-actor",None,NOW+1000).expect_err("direct pending supersede must refuse");
 match &error {
 LocusKitError::InvalidContent(reason) => assert!(reason.contains("state mutation rejected by gate:") && reason.contains("--supersede-->"), "wrong refusal text: {reason}"),
 _ => panic!("direct mutate_state must keep InvalidContent: {error:?}"),
 }
 assert_eq!(snapshot(&f),before, "backend SQLite={}: drawer/tunnel/audit snapshots must remain unchanged", f.path.is_some());
 assert_eq!(f.estate.get_drawer(&d.id).unwrap().unwrap().state(),State::Pending, "pending drawer must stay pending");
});}
