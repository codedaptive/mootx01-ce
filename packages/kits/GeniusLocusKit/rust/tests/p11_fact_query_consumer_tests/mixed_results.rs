// codechi:test rit
use std::{collections::BTreeMap, sync::Arc};

use fact_extraction_kit::FactShapeCatalog;
use genius_locus_kit::derivations::DerivationOutcome;
use locus_kit::adjectives::AdjectiveSensitivity;

use super::support::{capture, open, run_one, source_query, P11DutyExtractor, NOW};

#[test]
fn mixed_result_saves_queryable_survivor_and_persists_diagnostics() {
    let (mut kit,handle,_)=open();
    kit.activate_fact_extractor(Arc::new(P11DutyExtractor::new()),"mixed",&handle).unwrap();
    let source=capture(&kit,&handle,"Jacke works at Acme. Lee's birthday is February 30, 1988.",uuid::Uuid::new_v4(),AdjectiveSensitivity::Normal,NOW);
    let batch=run_one(&kit,&handle);
    assert_eq!((batch.completed_sources,batch.facts_filed,batch.candidates_rejected),(1,1,1));
    assert_eq!(kit.accepted_fact_derivation(&handle,&source).unwrap().unwrap().outcome,DerivationOutcome::CompleteWithResults);
    let page=kit.query_facts(&handle,&source_query(&source),None).unwrap();
    assert_eq!(page.facts.len(),1);assert_eq!(page.facts[0].fact.predicate,"works_at");
    assert_eq!(page.facts[0].canonical_value.normalized_value,"Acme");
    assert_eq!(kit.accepted_fact_rejection_reason_counts(&handle,&source).unwrap(),BTreeMap::from([("invalidCalendarValue".into(),1)]));

}
#[test]
fn all_bad_result_never_publishes_complete_empty() {
    let (mut kit,handle,_)=open();kit.activate_fact_extractor(Arc::new(P11DutyExtractor::new()),"all-bad",&handle).unwrap();
    let source=capture(&kit,&handle,"Lee's birthday is February 30, 1988.",uuid::Uuid::new_v4(),AdjectiveSensitivity::Normal,NOW);
    let batch=run_one(&kit,&handle);assert_eq!((batch.rejected_sources,batch.completed_sources,batch.facts_filed),(1,0,0));
    assert!(kit.accepted_fact_derivation(&handle,&source).unwrap().is_none());
    let page=kit.query_facts(&handle,&source_query(&source),None).unwrap();
    assert!(page.facts.is_empty());assert_eq!(page.coverage.completed_empty,0);
}
#[test]
fn rejected_typed_upgrade_retains_accepted_facts_and_diagnostics() {
    use genius_locus_kit::{preferred_worker::*,preferred_worker_control::PreferredWorkerConfiguration};
    let (mut kit,handle,_)=open();kit.activate_fact_extractor(Arc::new(P11DutyExtractor::new()),"mixed",&handle).unwrap();
    let source=capture(&kit,&handle,"Jacke works at Acme. Lee's birthday is February 30, 1988.",uuid::Uuid::new_v4(),AdjectiveSensitivity::Normal,NOW);
    run_one(&kit,&handle);let before=kit.accepted_fact_derivation(&handle,&source).unwrap().unwrap();
    let mut new=P11DutyExtractor::new();new.spec.model_id="rejected-upgrade".into();new.reject_all=true;
    // Register the actual workflow identity rather than duplicating its version tags.
    // The probe shares the upgrade specification, but emits one valid fact so its
    // accepted receipt exposes the recipe used by the public activation path.
    let recipe = {
        let (mut probe, probe_handle, _) = open();
        let mut provider = P11DutyExtractor::new();
        provider.spec = new.spec.clone();
        probe.activate_fact_extractor(Arc::new(provider), "reject", &probe_handle).unwrap();
        let id = capture(&probe, &probe_handle, "Jacke works at Acme.", uuid::Uuid::new_v4(), AdjectiveSensitivity::Normal, NOW);
        run_one(&probe, &probe_handle);
        probe.accepted_fact_derivation(&probe_handle, &id).unwrap().unwrap().provider_recipe_id
    };
    let profiles=vec![QualifiedWorkerProfile {task_id:"fact-extraction".into(),language:"en".into(),
        shape_ids:FactShapeCatalog::SHAPES.iter().map(|s|s.id.to_string()).collect(),package_id:before.package_id.clone(),
        provider_recipe_id:before.provider_recipe_id.clone(),contract_version:1,quality_profile_id:before.quality_profile_id.clone(),rank:1},
        QualifiedWorkerProfile {task_id:"fact-extraction".into(),language:"en".into(),shape_ids:FactShapeCatalog::SHAPES.iter().map(|s|s.id.to_string()).collect(),
        package_id:"rejected-upgrade@1".into(),provider_recipe_id:recipe,contract_version:1,quality_profile_id:"rejected-upgrade-profile".into(),rank:2}];
    kit.configure_preferred_worker(&handle,PreferredWorkerConfiguration {local_device_id:"local".into(),language:"en".into(),authorized_scope_ref:"scope".into(),
        catalog:profiles,resource_class:WorkerResourceClass::Desktop,policy:CoordinationPolicy::default()}).unwrap();
    let mut feature=FeaturePreference::enabled("fact-extraction");feature.upgrade_policy=ProviderUpgradePolicy {mode:ProviderUpgradeMode::SelectedSources,
        work_keys:vec![before.work_key.clone()],maximum_sources_per_batch:1};kit.set_feature_preference(&handle,&feature, 0).unwrap();
    kit.activate_fact_extractor(Arc::new(new),"reject",&handle).unwrap();assert_eq!(run_one(&kit,&handle).rejected_sources,1);
    assert_eq!(kit.accepted_fact_derivation(&handle,&source).unwrap().unwrap().result_id,before.result_id);
    let page=kit.query_facts(&handle,&source_query(&source),None).unwrap();assert_eq!(page.facts.len(),1);assert_eq!(page.facts[0].fact.object,"Acme");
    assert_eq!(kit.accepted_fact_rejection_reason_counts(&handle,&source).unwrap(),BTreeMap::from([("invalidCalendarValue".into(),1)]));
}
