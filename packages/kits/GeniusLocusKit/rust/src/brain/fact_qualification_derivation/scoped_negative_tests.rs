// codechi:test rit
// brain/fact_qualification_derivation/scoped_negative_tests.rs — a scoped
// negative's durability, bounds and use by fact acceptance.
// Over 150 lines: the tests of a scoped negative's durability, bounds and use by fact acceptance; the conversion splits a test file only past 300 lines.
use std::{collections::BTreeMap, sync::Arc};
use fact_extraction_kit::{FactQualificationMode, FactQualificationPolicy, FactShapeCatalog};
use locus_kit::{drawer_store::DrawerStore,drawer_store_sqlite::SqliteDrawerStore,
    estate_types::{OwnerCredentials,LatticeAnchor},drawer_operational::CaptureChannel,frames::CaptureFrame};
use persistence_kit::{Column, IsolationLevel, StoragePredicate as P, TypedValue as V};
use crate::derivations::{DerivationAcceptancePolicy, DerivationCoverage, DerivationDisposition, DerivationOutcome,
    DerivationResult, DerivationSourceSnapshot, DerivationStore, FactDerivationAdapter, SourceByteRange};
use crate::derivation_receiver::{validate_qualification_exclusions,QualificationProof::{Refused,Valid,Waiting}};
use crate::EstateCoordinator;

use super::FactQualificationDerivation;
use super::scoped_receipt_test_support::Qualifier;

#[test]
// slow: the qualification source capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn scoped_negative_is_durable_bounded_and_required_by_fact_acceptance() {
    // The estate's directory, with its queue sibling and sidecars, goes on pass and on panic.
    let dir=crate::test_scratch::ScratchDir::new("scoped-qualification");
    let path=dir.join("estate.sqlite");
    let store=Arc::new(SqliteDrawerStore::from_path(path.to_str().unwrap(),1000,None,5.0).unwrap());
    let storage=store.storage().unwrap();let mut coordinator=EstateCoordinator::new();
    let handle=coordinator.open(store.clone() as Arc<dyn DrawerStore>,OwnerCredentials::new("scoped-receipt"),0,100).unwrap();
    crate::hydration::open_estate_layout(storage.as_ref()).unwrap();
    let source=coordinator.capture(&handle,CaptureFrame::new("First chunk. Birthday in second chunk.",
        CaptureChannel::Typed,"fixture",LatticeAnchor::udc("004"),"test","test"),1000).unwrap();
    let estate_id=uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
    let policy=FactQualificationPolicy {mode:FactQualificationMode::Filter,profile_id:"scope-test".into(),
        qualified_for_filtering:true,languages:vec!["en".into()],positive_threshold:0.8,negative_threshold:0.2};
    let (disposition,digest)=FactQualificationDerivation::publish_exclusions(&estate_id,&source,&Qualifier,&policy,
        Some("en"),storage.clone(),1001,vec!["birthday".into(),"work".into()],SourceByteRange::new(0,12)).unwrap();
    assert_eq!(disposition,DerivationDisposition::Accepted);
    let derivations=DerivationStore::new(storage.clone());
    let whole=FactQualificationDerivation::work_key(&estate_id,&source,&Qualifier,&policy,Some("en"));
    assert_ne!(digest,whole.digest().unwrap());assert!(derivations.accepted(&whole).unwrap().is_none());
    let mut progress=crate::derivations::TypedFactProgress::default();
    progress.qualified_excluded_shapes.insert(digest.clone(),vec!["birthday".into(),"work".into()]);
    progress.qualified_exclusion_ranges.insert(digest.clone(),vec![SourceByteRange::new(0,12)]);
    assert!(FactQualificationDerivation::checkpoint_exclusions_current(&whole,&progress,&derivations).unwrap());
    let mut changed=whole.clone();changed.target_policy_revision.push_str("-changed");
    assert!(!FactQualificationDerivation::checkpoint_exclusions_current(&changed,&progress,&derivations).unwrap());
    progress.qualified_exclusion_ranges.get_mut(&digest).unwrap()[0].end=13;
    assert!(!FactQualificationDerivation::checkpoint_exclusions_current(&whole,&progress,&derivations).unwrap());

    assert!(!store.get_drawer(&source.id).unwrap().unwrap().are_facts_extracted());
    // A model-free receiver needs only the existing trusted base policy;
    // the scope-specific work policy is derived and checked by the receiver.

    let pointers=storage.row_store().query("derivation_acceptance",Some(&P::Eq(Column::new("derivation_acceptance","work_key_digest"),V::Text(digest.clone()))),&[],Some(1),None).unwrap();
    let Some(V::Text(id))=pointers[0].get("result_id") else {panic!("accepted id")};
    let receipt=derivations.result(id).unwrap().unwrap();
    let base_policy=DerivationAcceptancePolicy::new(&whole.task_id,&whole.semantic_recipe_id,&whole.catalog_id,
        &whole.target_policy_revision,BTreeMap::from([(policy.profile_id.clone(),1)]));
    let receiver_policies=crate::derivation_receiver::DerivationReceiverPolicies::new(vec![base_policy],vec![]);
    let mislabeled=DerivationResult::new(whole.clone(),&receipt.producer_device_id,&receipt.package_id,
        &receipt.provider_recipe_id,&receipt.quality_profile_id,DerivationOutcome::FilteredNegative,
        receipt.coverage.clone(),vec![],1002).unwrap();
    derivations.stage(&mislabeled).unwrap();
    assert_eq!(coordinator.accept_transferred_derivation(&handle,&mislabeled.result_id,&receiver_policies,1_700_000_000_000).unwrap(),DerivationDisposition::Refused);
    assert!(derivations.accepted(&whole).unwrap().is_none(),"a chunk cannot settle the whole-source key");
    // Clear only the local acceptance so the public receiver must resolve
    // and accept this arbitrary chunk from that base policy.
    storage.row_store().delete("derivation_acceptance",&P::Eq(Column::new("derivation_acceptance","work_key_digest"),V::Text(digest.clone()))).unwrap();
    assert_eq!(coordinator.accept_transferred_derivation(&handle,&receipt.result_id,&receiver_policies,1_700_000_000_000).unwrap(),DerivationDisposition::Accepted);
    assert_eq!(receipt.coverage.requested_shape_ids,vec!["birthday","work"]);
    assert_eq!(receipt.coverage.omitted_ranges,vec![SourceByteRange::new(12,source.content.len() as i64)]);
    assert_eq!(receipt.coverage.qualification_scope(source.content.len()),Some(SourceByteRange::new(0,12)));
    assert!(!receipt.coverage.validates(source.content.len(),DerivationOutcome::CompleteEmpty));
    let work=FactDerivationAdapter::typed_work_key(&estate_id,&source);
    let make=|reason:String|DerivationResult::new(work.clone(),"test","test","test","test",
        DerivationOutcome::CompleteEmpty,DerivationCoverage::new(vec!["birthday".into(),"work".into()],
            BTreeMap::from([("birthday".into(),vec![SourceByteRange::new(0,source.content.len() as i64)]),
                ("work".into(),vec![SourceByteRange::new(0,source.content.len() as i64)])]),vec![],true,Some(reason)),vec![],1002).unwrap();
    let good=make(format!("qualified-exclusions-v2:{digest}@0:12=birthday,work"));
    assert_eq!(validate_qualification_exclusions(&good,storage.row_store().as_ref(),source.content.len(),None).unwrap(),Valid);
    // The coverage check counts the result it writes current:
    // the scoped clause's digest is the key derived from the current base
    // qualification, its shapes and its range.
    use crate::fact_query_coverage::exclusions_current;
    let shapes:std::collections::BTreeSet<String>=["birthday".to_string(),"work".to_string()].into();
    progress.qualified_exclusion_ranges.get_mut(&digest).unwrap()[0].end=12;
    let produced=make(progress.coverage().reason.unwrap());
    assert_eq!(produced.coverage.reason,good.coverage.reason);
    assert!(exclusions_current(&produced,&shapes,Some(&whole)));
    assert!(!exclusions_current(&produced,&shapes,Some(&changed)));
    assert!(!exclusions_current(&produced,&shapes,None));
    // A query for shapes the clause does not exclude does not depend on it.
    assert!(exclusions_current(&produced,&["location".to_string()].into(),None));
    // A whole clause names the base key itself, written v2 or stored as v1.
    for prefix in ["qualified-exclusions-v2:","qualified-exclusions-v1:"] {
        let whole_clause=make(format!("{prefix}{}=birthday,work",whole.digest().unwrap()));
        assert!(exclusions_current(&whole_clause,&shapes,Some(&whole)),"{prefix}");
        assert!(!exclusions_current(&whole_clause,&shapes,Some(&changed)),"{prefix}");
    }
    // A digest nothing accepted here waits for its receipt.
    assert_eq!(validate_qualification_exclusions(&make(format!("qualified-exclusions-v2:{}@0:12=birthday,work","a".repeat(64))),
        storage.row_store().as_ref(),source.content.len(),None).unwrap(),Waiting);
    for reason in [format!("qualified-exclusions-v2:{digest}@0:13=birthday,work"),
        format!("qualified-exclusions-v2:{digest}@0:12=location"),
        format!("qualified-exclusions-v1:{digest}=birthday,work")] {
        assert_eq!(validate_qualification_exclusions(&make(reason),storage.row_store().as_ref(),source.content.len(),None).unwrap(),Refused);
    }
    // The cited pointer names the receipt's source revision, not this one.
    let mut stale=good.clone();stale.work_key.source_revision.content_digest="b".repeat(64);
    assert_eq!(validate_qualification_exclusions(&stale,storage.row_store().as_ref(),source.content.len(),None).unwrap(),Refused);
    let mut wrong_task=receipt.clone();wrong_task.work_key.task_id="fact-extraction".into();
    let wrong=DerivationResult::new(wrong_task.work_key,"test","test","test",&policy.profile_id,
        DerivationOutcome::FilteredNegative,receipt.coverage.clone(),vec![],1003).unwrap();
    derivations.stage(&wrong).unwrap();
    let snapshot=DerivationSourceSnapshot::new(wrong.work_key.source_revision.clone(),&source.content,true,true);
    let accept=DerivationAcceptancePolicy::new(&wrong.work_key.task_id,&wrong.work_key.semantic_recipe_id,
        &wrong.work_key.catalog_id,&wrong.work_key.target_policy_revision,BTreeMap::from([(policy.profile_id.clone(),1)]));
    assert_eq!(derivations.prepare(&wrong.result_id,Some(&snapshot),&accept,None).unwrap().disposition,DerivationDisposition::Invalid);
    // A meeting-only selection is durable without claiming that the
    // canonical event shape was negative. Transfer needs no classifier.
    let (status,selection_digest,selection_coverage)=FactQualificationDerivation::publish_template_selection(
        &estate_id,&source,&Qualifier,&policy,Some("en"),storage.clone(),1004,
        "focused-catalog-test-v1",vec!["meeting-v1".into()],SourceByteRange::new(0,12)).unwrap();
    assert_eq!(status,DerivationDisposition::Accepted);
    let mut selected=crate::derivations::TypedFactProgress::default();
    selected.template_selections.insert(selection_digest.clone(),selection_coverage.clone());
    assert!(selected.qualified_excluded_shapes.is_empty());
    assert!(FactQualificationDerivation::checkpoint_exclusions_current(&whole,&selected,&derivations).unwrap());
    let mut selected_work=whole.clone();
    selected_work.target_policy_revision=selection_coverage.template_selection_policy_revision(&whole.target_policy_revision).unwrap();
    let selected_receipt=derivations.accepted(&selected_work).unwrap().unwrap();
    assert_eq!(selected_receipt.outcome,DerivationOutcome::CompleteEmpty);
    assert!(selected_receipt.coverage.qualification_scope(source.content.len()).is_none());
    let selected_result=make(selected.coverage().reason.unwrap());
    assert!(exclusions_current(&selected_result,&shapes,Some(&whole)));
    assert!(!exclusions_current(&selected_result,&shapes,Some(&changed)));
    assert!(!exclusions_current(&selected_result,&["location".to_string()].into(),None));
    assert_eq!(validate_qualification_exclusions(&selected_result,storage.row_store().as_ref(),source.content.len(),Some(&receiver_policies)).unwrap(),Valid);
    storage.row_store().delete("derivation_acceptance",&P::Eq(Column::new("derivation_acceptance","work_key_digest"),V::Text(selection_digest.clone()))).unwrap();
    assert_eq!(validate_qualification_exclusions(&selected_result,storage.row_store().as_ref(),source.content.len(),Some(&receiver_policies)).unwrap(),Waiting);
    assert_eq!(coordinator.accept_transferred_derivation(&handle,&selected_receipt.result_id,&receiver_policies,1_700_000_000_000).unwrap(),DerivationDisposition::Accepted);
    assert_eq!(validate_qualification_exclusions(&selected_result,storage.row_store().as_ref(),source.content.len(),Some(&receiver_policies)).unwrap(),Valid);
    selected.template_selections.get_mut(&selection_digest).unwrap().reason=Some("template-selection-v1:[\"changed-catalog\",[\"meeting-v1\"],{\"start\":0,\"end\":12}]".into());
    assert!(!FactQualificationDerivation::checkpoint_exclusions_current(&whole,&selected,&derivations).unwrap());
    assert_eq!(validate_qualification_exclusions(&make(selected.coverage().reason.unwrap()),storage.row_store().as_ref(),source.content.len(),None).unwrap(),Refused);
    assert!(derivations.accepted(&whole).unwrap().is_none());
    let mut old_work=work.clone();old_work.target_policy_revision=format!("fact-catalog-v1:{}",FactShapeCatalog::DIGEST);
    assert_ne!(old_work.digest().unwrap(),work.digest().unwrap());
    let old=DerivationResult::new(old_work.clone(),"legacy","legacy","legacy","legacy",DerivationOutcome::CompleteEmpty,
        DerivationCoverage::new(vec!["birthday".into()],BTreeMap::from([("birthday".into(),vec![SourceByteRange::new(0,source.content.len() as i64)])]),vec![],true,None),vec![],1000).unwrap();
    derivations.stage(&old).unwrap();
    let old_policy=DerivationAcceptancePolicy::new(&old_work.task_id,&old_work.semantic_recipe_id,&old_work.catalog_id,
        &old_work.target_policy_revision,BTreeMap::from([("legacy".into(),1)]));
    let snapshot=DerivationSourceSnapshot::new(old_work.source_revision.clone(),&source.content,true,true);
    let prepared=derivations.prepare(&old.result_id,Some(&snapshot),&old_policy,None).unwrap().prepared.unwrap();
    storage.transaction(IsolationLevel::Serializable,&mut |tx| {
        DerivationStore::commit(&prepared,&snapshot,tx.row_store().as_ref()).unwrap();Ok(())
    }).unwrap();
    assert!(derivations.accepted(&old_work).unwrap().is_some());assert!(derivations.accepted(&work).unwrap().is_none());
}
