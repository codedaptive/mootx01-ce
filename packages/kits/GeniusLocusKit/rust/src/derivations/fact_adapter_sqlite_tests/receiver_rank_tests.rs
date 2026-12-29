// codechi:test rit
//! Receiver ranking: active-recipe selection, local ranks, and survivor restore.
//! Over 150 lines: the tests of receiver ranking; the conversion splits a test file only past 300 lines.

use super::*;
use super::test_support::*;

/// One fact source and receiver policies that rank three quality profiles:
/// best 9, strong 5, weak 2.
struct RankFixture {
    coordinator: EstateCoordinator, handle: EstateHandle, storage: Arc<dyn Storage>,
    work: WorkKey, policies: DerivationReceiverPolicies, source_length: usize, _root: ScratchDir, source: Drawer,
}

fn rank_fixture(name: &str) -> RankFixture {
    let root=ScratchDir::new(name);
    let (a,ah,astore,storage)=peer(&root.join("rank.sqlite"));
    // Rank arbitration needs the source identity and content, not intake enrichment.
    let source=a.estate_for(&ah).unwrap().capture(CaptureFrame::new("A friendly hello.",CaptureChannel::Typed,"rank",LatticeAnchor::udc("000"),"test","test-v1"),NOW).unwrap();
    let source=astore.get_drawer(&source.id).unwrap().unwrap();
    let work=FactDerivationAdapter::work_key(&uuid::Uuid::from_bytes(ah.estate_uuid).to_string(),&source);
    let policy=DerivationAcceptancePolicy::new(&work.task_id,&work.semantic_recipe_id,&work.catalog_id,&work.target_policy_revision,
        BTreeMap::from([("best".into(),9),("strong".into(),5),("weak".into(),2)]));
    RankFixture {coordinator:a,handle:ah,storage,work,policies:DerivationReceiverPolicies::new(vec![policy],vec![]),
        source_length:source.content.len(),_root:root,source}
}

/// A staged complete-empty result for the fixture's work under `profile` (an
/// empty result needs no fact rows, so only the rank decides).
fn staged_result(f: &RankFixture, profile: &str, offset: i64) -> DerivationResult { staged_under(f,profile,offset,"recipe") }

/// `staged_result` under provider recipe `recipe`.
fn staged_under(f: &RankFixture, profile: &str, offset: i64, recipe: &str) -> DerivationResult {
    let result=publication_under(f,profile,offset,recipe);
    DerivationStore::new(f.storage.clone()).stage(&result).unwrap();
    result
}

/// The complete-empty publication `staged_result` stages, not yet staged.
fn publication(f: &RankFixture, profile: &str, offset: i64) -> DerivationResult { publication_under(f,profile,offset,"recipe") }

fn publication_under(f: &RankFixture, profile: &str, offset: i64, recipe: &str) -> DerivationResult {
    let shape=FactDerivationAdapter::SHAPE_ID;
    DerivationResult::new(f.work.clone(),"peer","model@1",recipe,profile,DerivationOutcome::CompleteEmpty,
        DerivationCoverage::new(vec![shape.into()],BTreeMap::from([(shape.into(),vec![SourceByteRange::new(0,f.source_length as i64)])]),vec![],true,None),
        vec![],NOW+offset).unwrap()
}

fn stored_rank(f: &RankFixture, result: &DerivationResult) -> Option<i64> {
    f.storage.row_store().query("derivation_results",Some(&StoragePredicate::Eq(Column::new("derivation_results","id"),
        TypedValue::Text(result.result_id.clone()))),&[],Some(1),None).unwrap().first()
        .and_then(|row| match row.values.get("quality_rank") { Some(TypedValue::Int(rank)) => Some(*rank), _ => None })
}

/// The delete a peer's discard or retraction sends by sync.
fn delete_by_sync(f: &RankFixture, result: &DerivationResult) {
    f.storage.row_store().delete("derivation_results",&StoragePredicate::Eq(Column::new("derivation_results","id"),
        TypedValue::Text(result.result_id.clone()))).unwrap();
}

fn accepted_id(f: &RankFixture) -> Option<String> {
    DerivationStore::new(f.storage.clone()).accepted(&f.work).unwrap().map(|r| r.result_id)
}

/// Makes `recipe` this estate's active fact-extractor recipe in LocusKit's
/// registry, as `activate_fact_extractor` leaves it.
fn activate_recipe(f: &RankFixture, recipe: &str) {
    let registry=FactExtractorModelStore::new(f.storage.clone());
    registry.upsert(&FactExtractorModelRow::new(recipe.into(),"test".into(),"model".into(),
        "1".into(),"1".into(),"test".into(),1_000,
        8,false)).unwrap();
    registry.activate(recipe).unwrap();
}

fn pointers(f: &RankFixture) -> Vec<BTreeMap<String,TypedValue>> {
    f.storage.row_store().query("derivation_acceptance",None,&[],None,None).unwrap()
        .into_iter().map(|row| row.values.into_iter().collect()).collect()
}

/// The receiver selects the active recipe's result at equal rank, whichever
/// identity is lower and whichever arrives first.
#[test]
fn sqlite_receiver_selects_the_active_recipe() {
    for active in ["old","new"] { for active_arrives_first in [false,true] {
        let f=rank_fixture(&format!("rank-active-{active}-{active_arrives_first}"));
        activate_recipe(&f,active);
        let old=staged_under(&f,"strong",1,"old");let new=staged_under(&f,"strong",2,"new");
        let (winner,loser)=if active=="new" {(&new,&old)} else {(&old,&new)};
        let (first,second)=if active_arrives_first {(winner,loser)} else {(loser,winner)};
        assert_eq!(f.coordinator.accept_transferred_derivation(&f.handle,&first.result_id,&f.policies,NOW).unwrap(),DerivationDisposition::Accepted);
        assert_eq!(f.coordinator.accept_transferred_derivation(&f.handle,&second.result_id,&f.policies,NOW).unwrap(),
            if active_arrives_first {DerivationDisposition::Retained} else {DerivationDisposition::Accepted});
        assert_eq!(accepted_id(&f),Some(winner.result_id.clone()),"active {active}, arriving first {active_arrives_first}");
    }}
}

/// The receiver keeps rank above the active recipe and retains a same-recipe
/// replay without writing the pointer.
#[test]
fn sqlite_receiver_active_recipe_keeps_rank_and_retains_a_replay() {
    let f=rank_fixture("rank-active-replay");
    activate_recipe(&f,"new");
    let ranked=staged_under(&f,"best",1,"old");let active=staged_under(&f,"strong",2,"new");
    f.coordinator.accept_transferred_derivation(&f.handle,&active.result_id,&f.policies,NOW).unwrap();
    assert_eq!(f.coordinator.accept_transferred_derivation(&f.handle,&ranked.result_id,&f.policies,NOW).unwrap(),
        DerivationDisposition::Accepted,"a higher rank wins over the active recipe");

    let g=rank_fixture("rank-active-replay-same");
    activate_recipe(&g,"new");
    let one=staged_under(&g,"strong",1,"new");let two=staged_under(&g,"strong",2,"new");
    let (lower,higher)=if one.result_id<two.result_id {(one,two)} else {(two,one)};
    assert_eq!(g.coordinator.accept_transferred_derivation(&g.handle,&higher.result_id,&g.policies,NOW).unwrap(),DerivationDisposition::Accepted);
    let pointer=pointers(&g);
    assert_eq!(g.coordinator.accept_transferred_derivation(&g.handle,&lower.result_id,&g.policies,NOW).unwrap(),
        DerivationDisposition::Retained,"the lower-identity replay of the same recipe and content does not move the pointer");
    assert_eq!(pointers(&g),pointer);
}

/// `commit` records this device's rank on an accepted and on a retained
/// result; a row this device never ranked has none.
#[test]
fn sqlite_commit_records_the_local_rank() {
    let f=rank_fixture("rank-recorded");
    let strong=staged_result(&f,"strong",1);let weak=staged_result(&f,"weak",2);
    assert_eq!(stored_rank(&f,&strong),None,"a staged row carries no rank until this device ranks it");
    f.coordinator.reconcile_derived_artifacts(&f.handle,16,NOW,&f.policies).unwrap();
    assert_eq!(stored_rank(&f,&strong),Some(5));
    assert_eq!(stored_rank(&f,&weak),Some(2),"a retained result records its rank too");
    assert_eq!(accepted_id(&f),Some(strong.result_id.clone()));
}

/// The receiver restores its best surviving result after the accepted one is
/// deleted.
#[test]
fn sqlite_receiver_restores_the_best_survivor() {
    let f=rank_fixture("rank-restore");
    let weak=staged_result(&f,"weak",1);let best=staged_result(&f,"best",2);let strong=staged_result(&f,"strong",3);
    f.coordinator.reconcile_derived_artifacts(&f.handle,16,NOW,&f.policies).unwrap();
    assert_eq!(accepted_id(&f),Some(best.result_id.clone()));
    delete_by_sync(&f,&best);
    assert_eq!(accepted_id(&f),None,"the pointer names a missing result");
    let report=f.coordinator.reconcile_derived_artifacts(&f.handle,16,NOW+1000,&f.policies).unwrap();
    assert_eq!(report.restored,1);
    assert_eq!(accepted_id(&f),Some(strong.result_id.clone()),"the strong survivor, not the weak one and not whichever arrives next");
    assert_eq!(stored_rank(&f,&weak),Some(2));
}

/// A result arriving after the accepted one is deleted is ranked against the
/// restored survivor.
#[test]
fn sqlite_arrival_is_ranked_against_the_restored_survivor() {
    let f=rank_fixture("rank-arrival");
    let best=staged_result(&f,"best",1);let strong=staged_result(&f,"strong",2);
    f.coordinator.reconcile_derived_artifacts(&f.handle,16,NOW,&f.policies).unwrap();
    delete_by_sync(&f,&best);
    let late=staged_result(&f,"weak",3);
    assert_eq!(f.coordinator.accept_transferred_derivation(&f.handle,&late.result_id,&f.policies,NOW).unwrap(),DerivationDisposition::Retained,
        "the weak arrival loses to the restored strong survivor");
    assert_eq!(accepted_id(&f),Some(strong.result_id.clone()));
}

/// A survivor that no longer validates is passed over for the next one: a
/// stored rank orders the candidates, the acceptance itself decides.
#[test]
fn sqlite_survivor_that_no_longer_validates_is_skipped() {
    let f=rank_fixture("rank-skip");
    let best=staged_result(&f,"best",1);staged_result(&f,"strong",2);let weak=staged_result(&f,"weak",3);
    f.coordinator.reconcile_derived_artifacts(&f.handle,16,NOW,&f.policies).unwrap();
    delete_by_sync(&f,&best);
    // The receiver's policy no longer qualifies the strong profile.
    let narrowed=DerivationReceiverPolicies::new(vec![DerivationAcceptancePolicy::new(&f.work.task_id,&f.work.semantic_recipe_id,
        &f.work.catalog_id,&f.work.target_policy_revision,BTreeMap::from([("weak".into(),2)]))],vec![]);
    let report=f.coordinator.reconcile_derived_artifacts(&f.handle,16,NOW+1000,&narrowed).unwrap();
    assert_eq!(report.restored,1);
    assert_eq!(accepted_id(&f),Some(weak.result_id.clone()));
}

/// A survivor whose acceptance fails with an error is passed over: the pass
/// succeeds and the next survivor is restored.
#[test]
fn sqlite_survivor_whose_acceptance_fails_is_skipped() {
    let mut f=rank_fixture("rank-throws");
    let best=staged_result(&f,"best",1);let strong=staged_result(&f,"strong",2);let weak=staged_result(&f,"weak",3);
    f.coordinator.reconcile_derived_artifacts(&f.handle,16,NOW,&f.policies).unwrap();
    delete_by_sync(&f,&best);
    let broken=strong.result_id.clone();
    f.coordinator.receiver_acceptance_fault=Some(Arc::new(move |id: &str| if id==broken { Err("survivor fault".into()) } else { Ok(()) }));
    let report=f.coordinator.reconcile_derived_artifacts(&f.handle,16,NOW+1000,&f.policies).expect("one broken survivor never fails the pass");
    assert_eq!(report.restored,1);
    assert_eq!(accepted_id(&f),Some(weak.result_id.clone()));
}

/// The receiver records the gate that decided each acceptance: policy, then
/// commit, then the accepted pointer. Swift twin: `receiverRecordsTheDecidingGate`.
#[test]
fn sqlite_receiver_records_the_deciding_gate() {
    use crate::derivations::{ReceiverAcceptanceDecision, ReceiverAcceptanceStage};
    let mut f=rank_fixture("rank-decision");
    let unranked=staged_result(&f,"unranked",1);let best=staged_result(&f,"best",2);
    let rows=[
        (&unranked,ReceiverAcceptanceStage::Policy,DerivationDisposition::Refused),
        (&best,ReceiverAcceptanceStage::Commit,DerivationDisposition::Accepted),
        (&best,ReceiverAcceptanceStage::AlreadyAccepted,DerivationDisposition::Retained),
    ];
    for (result,stage,disposition) in rows {
        assert_eq!(f.coordinator.accept_transferred_derivation(&f.handle,&result.result_id,&f.policies,NOW).unwrap(),disposition,"{stage:?}");
        assert_eq!(f.coordinator.receiver_acceptance_decision(&f.handle),
            Some(ReceiverAcceptanceDecision { stage, disposition, reason: None }));
    }
    f.coordinator.close(&f.handle).unwrap();
    assert_eq!(f.coordinator.receiver_acceptance_decision(&f.handle),None,"close drops the estate's decision");
}

/// A survivor this device never ranked (a result retained without a rank)
/// is still restored, after the ranked ones.
#[test]
fn sqlite_unranked_survivor_is_restored() {
    let f=rank_fixture("rank-unranked");
    let best=staged_result(&f,"best",1);let strong=staged_result(&f,"strong",2);
    f.coordinator.reconcile_derived_artifacts(&f.handle,16,NOW,&f.policies).unwrap();
    f.storage.row_store().update("derivation_results",BTreeMap::from([("quality_rank".to_string(),TypedValue::Null)]),
        &StoragePredicate::Eq(Column::new("derivation_results","id"),TypedValue::Text(strong.result_id.clone()))).unwrap();
    assert_eq!(stored_rank(&f,&strong),None);
    delete_by_sync(&f,&best);
    let report=f.coordinator.reconcile_derived_artifacts(&f.handle,16,NOW+1000,&f.policies).unwrap();
    assert_eq!(report.restored,1);
    assert_eq!(accepted_id(&f),Some(strong.result_id.clone()));
}

/// A source whose out-selected result was discarded still reports partial
/// coverage.
#[test]
fn sqlite_out_selected_and_discarded_keeps_partial_coverage() {
    let f=rank_fixture("coverage-out-selected");
    let work=FactDerivationAdapter::typed_work_key(&uuid::Uuid::from_bytes(f.handle.estate_uuid).to_string(),&f.source);
    let shapes:Vec<String>=FactShapeCatalog::SHAPES.iter().map(|s|s.id.into()).collect();
    let store=DerivationStore::new(f.storage.clone());
    let policy=DerivationAcceptancePolicy::new(&work.task_id,&work.semantic_recipe_id,&work.catalog_id,&work.target_policy_revision,
        BTreeMap::from([("strong".into(),5),("weak".into(),2)]));
    let snapshot=DerivationSourceSnapshot::new(work.source_revision.clone(),f.source.content.clone(),true,true);
    let validate=|_:&DerivationResult,_:&BTreeMap<String,Vec<u8>>,_:&DerivationSourceSnapshot| Ok(true);
    // A partial publication carries its canonical-facts artifact (an empty
    // fact list is enough: the two ranks differ, so no payload is compared).
    let payload=br#"{"facts":[]}"#.to_vec();
    let artifact=DerivationArtifactRef::new("canonical-facts-v1","kg-canonical-facts.v1",1,
        DerivationIdentity::raw_digest(&payload),payload.len() as i64,1);
    let publish=|profile:&str,offset:i64| {
        let result=DerivationResult::new(work.clone(),"local","model@1","recipe",profile,DerivationOutcome::Partial,
            DerivationCoverage::new(shapes.clone(),BTreeMap::from([(shapes[0].clone(),vec![SourceByteRange::new(0,5)])]),
                vec![SourceByteRange::new(5,f.source_length as i64)],false,None),vec![artifact.clone()],NOW+offset).unwrap();
        store.stage(&result).unwrap();
        store.stage_part(&DerivationResultPart::new(result.result_id.clone(),"canonical-facts-v1",0,payload.clone())).unwrap();
        let prepared=store.prepare(&result.result_id,Some(&snapshot),&policy,Some(&validate)).unwrap().prepared.unwrap();
        (result.clone(),DerivationStore::commit(&prepared,&snapshot,f.storage.row_store().as_ref()).unwrap())
    };
    assert_eq!(publish("strong",1).1,DerivationDisposition::Accepted);
    let (weak,disposition)=publish("weak",2);
    assert_eq!(disposition,DerivationDisposition::Retained,"the weaker publication loses the selection");
    assert!(store.discard_unaccepted(&weak.result_id).unwrap(),"the out-selected result is discarded");
    let mut works_at=query(&f.source.id);works_at.predicate_ids=vec!["works_at".into()];
    let coverage=f.coordinator.fact_query_coverage(&f.handle,&works_at).unwrap();
    assert_eq!((coverage.partial,coverage.deferred,coverage.legacy_unknown,coverage.complete),(1,0,0,false));
}

/// A source with more than 64 attempt records still finds its older unranked
/// publication: attempt records never count toward the candidate limit.
#[test]
fn sqlite_survivor_behind_many_attempt_records_is_restored() {
    let f=rank_fixture("rank-attempts");
    let best=staged_result(&f,"best",1);
    // A publication whose ID sorts in the upper half, so 65 attempt records
    // below it come quickly.
    let strong=(2..).map(|offset| publication(&f,"strong",offset)).find(|r| r.result_id.as_str()>="8").unwrap();
    DerivationStore::new(f.storage.clone()).stage(&strong).unwrap();
    f.coordinator.reconcile_derived_artifacts(&f.handle,16,NOW,&f.policies).unwrap();
    f.storage.row_store().update("derivation_results",BTreeMap::from([("quality_rank".to_string(),TypedValue::Null)]),
        &StoragePredicate::Eq(Column::new("derivation_results","id"),TypedValue::Text(strong.result_id.clone()))).unwrap();
    // Attempt records (no artifact, coverage not complete) until 65 of them
    // sort before the publication in result-ID order.
    let store=DerivationStore::new(f.storage.clone());
    let (mut before,mut offset)=(0,1_000_000);
    while before<65 {
        let attempt=DerivationResult::new(f.work.clone(),"local","model@1","recipe","weak",DerivationOutcome::Partial,
            DerivationCoverage::new(vec![FactDerivationAdapter::SHAPE_ID.into()],BTreeMap::new(),
                vec![SourceByteRange::new(0,f.source_length as i64)],false,Some("attempt".into())),vec![],NOW+offset).unwrap();
        store.stage(&attempt).unwrap();
        if attempt.result_id<strong.result_id { before+=1; }
        offset+=1;
    }
    delete_by_sync(&f,&best);
    let report=f.coordinator.reconcile_derived_artifacts(&f.handle,16,NOW+100_000,&f.policies).unwrap();
    assert_eq!(report.restored,1);
    assert_eq!(accepted_id(&f),Some(strong.result_id.clone()));
}
