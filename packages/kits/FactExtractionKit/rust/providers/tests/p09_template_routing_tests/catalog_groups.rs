// codechi:test rit
use fact_extraction_kit::*;
use fact_extraction_kit_providers::tiny_fact_template_adapter::TinyFactTemplateAdapter;

use super::support::{combined_output, group_output, grouped_request, grouping_spec, template_keys};

#[test]
fn catalog_groups_keep_work_together_and_preserve_all_source_bytes() {
    use std::{collections::BTreeSet,sync::{Arc,Mutex}};
    let r=grouped_request();let calls=Arc::new(Mutex::new(Vec::<String>::new()));let observed=Arc::clone(&calls);
    let budget=r.work_budget.clone();
    let provider=TinyFactTemplateAdapter::new(grouping_spec(),move|prompt,actual_budget|{
        assert_eq!(actual_budget,&budget);
        observed.lock().unwrap().push(prompt.to_owned());group_output(prompt,false,false)
    });
    let result=provider.extract_shaped(&r).unwrap();let prompts=calls.lock().unwrap();
    assert_eq!(prompts.len(),FactShapeCatalog::SHAPES.len());
    let mut keys=Vec::new();
    for prompt in prompts.iter() {
        let group=template_keys(prompt);assert!((1..=3).contains(&group.len()));
        assert!(prompt.contains(&format!("### Text:\n{}\n\n<|output|>",r.request.source_text)));
        if group.contains("employment") {assert_eq!(group,BTreeSet::from(["employment".into(),"occupations".into(),"skills".into()]));}
        keys.extend(group);
    }
    assert_eq!(keys.len(),keys.iter().collect::<BTreeSet<_>>().len());
    assert_eq!(keys.len(),FactShapeCatalog::SHAPES.iter().map(|s|s.predicates.len()).sum::<usize>());
    assert_eq!(result.canonical_candidates.len(),2);
    assert!(result.canonical_candidates.iter().any(|c|c.candidate.predicate=="works_at" && c.candidate.object=="Acme"));
    assert!(result.coverage.complete);
    assert_eq!(result.coverage.covered_spans_by_shape.keys().cloned().collect::<BTreeSet<_>>(),FactShapeCatalog::SHAPES.iter().map(|s|s.id.to_owned()).collect());
    assert!(result.coverage.covered_spans_by_shape.values().all(|spans|spans==&r.request.eligible_source_spans));
}
#[test]
fn completed_groups_preserve_results_and_omission_diagnostics() {
    let r=grouped_request();
    let rejected=TinyFactTemplateAdapter::new(grouping_spec(),|prompt,_|group_output(prompt,true,false)).extract_shaped(&r).unwrap();
    assert_eq!(rejected.canonical_candidates.len(),2);assert_eq!(rejected.outcome,ShapedFactOutcome::CompleteWithResults);
    assert!(rejected.coverage.complete);assert!(rejected.rejected_reasons.contains(&"unvalidated_source_clause".into()));
    let omitted=TinyFactTemplateAdapter::new(grouping_spec(),|prompt,_|group_output(prompt,false,true)).extract_shaped(&r).unwrap();
    assert!(omitted.rejected_reasons.contains(&"missing_relation:prefers".into()));assert!(!omitted.coverage.complete);
    assert!(!omitted.coverage.covered_spans_by_shape.contains_key("preference"));
    assert!(omitted.coverage.unattempted_shape_ids.contains(&"preference".to_string()));
    assert_eq!(omitted.outcome,ShapedFactOutcome::Partial);assert_eq!(omitted.canonical_candidates.len(),2);
    let failed_later=TinyFactTemplateAdapter::new(grouping_spec(),|prompt,_| {
        if template_keys(prompt).contains("employment") {Err(FactExtractionError::NeedsSubdivision("fixture output budget".into()))}
        else {group_output(prompt,false,false)}
    });
    let partial=failed_later.extract_shaped(&r).unwrap();
    assert_eq!(partial.outcome,ShapedFactOutcome::Partial);assert!(!partial.coverage.complete);
    assert_eq!(partial.canonical_candidates.len(),1);
    assert!(partial.coverage.unattempted_shape_ids.contains(&"work".into()));
}
#[test]
fn groups_share_one_fact_budget_and_deadline() {
    use std::sync::{Arc,atomic::{AtomicUsize,Ordering}};
    let mut r=grouped_request();r.request.maximum_facts=1;r.work_budget.maximum_facts=1;
    let provider=TinyFactTemplateAdapter::new(grouping_spec(),|prompt,_|group_output(prompt,false,false));
    let partial=provider.extract_shaped(&r).unwrap();
    assert_eq!(partial.outcome,ShapedFactOutcome::Partial);assert_eq!(partial.canonical_candidates.len(),1);
    let calls=Arc::new(AtomicUsize::new(0));let observed=Arc::clone(&calls);
    let expired=TinyFactTemplateAdapter::new(grouping_spec(),move|prompt,_|{
        observed.fetch_add(1,Ordering::SeqCst);group_output(prompt,false,false)
    });
    r=grouped_request();r.work_budget.deadline_unix_milliseconds=Some(0);
    assert!(matches!(expired.extract_shaped(&r),Err(FactExtractionError::TimedOut(_))));
    assert_eq!(calls.load(Ordering::SeqCst),0);
}

#[test]
fn each_shape_is_generated_once_without_speculative_combined_pass() {
    use std::sync::{Arc,atomic::{AtomicUsize,Ordering}};
    let calls=Arc::new(AtomicUsize::new(0));let observed=Arc::clone(&calls);
    let provider=TinyFactTemplateAdapter::new(grouping_spec(),move|prompt,_|{
        observed.fetch_add(1,Ordering::SeqCst);Ok(combined_output(prompt,false,false))
    });
    let result=provider.extract_shaped(&grouped_request()).unwrap();
    assert_eq!(calls.load(Ordering::SeqCst),FactShapeCatalog::SHAPES.len());assert!(result.coverage.complete);assert_eq!(result.canonical_candidates.len(),2);
}
