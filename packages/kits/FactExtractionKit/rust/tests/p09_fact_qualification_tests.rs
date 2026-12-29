// codechi:test zit
use fact_extraction_kit::*;
use serde::Deserialize;
use std::collections::{BTreeMap, HashSet};

// Synthetic classifier outputs protect the routing contract, not model quality.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Source {
    #[serde(rename = "estateID")] estate_id: String,
    #[serde(rename = "sourceID")] source_id: String,
    text: String, digest: String, context_revision: String, eligible_spans: Vec<FactSourceSpan>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Row {
    id: String, mode: String, language: String, qualified: bool, truncated: bool,
    default_score: f64, scores: BTreeMap<String, f64>, score_mutation: String,
    identity_mutation: String, covered_spans: Vec<FactSourceSpan>, failure: Option<String>,
    expected_disposition: String, expected_route: String, expected_coverage_complete: bool,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Fixture {
    #[serde(rename = "catalogID")] catalog_id: String,
    catalog_digest: String, catalog_version: usize,
    #[serde(rename = "shapeIDs")] shape_ids: Vec<String>, source: Source,
    #[serde(rename = "packageID")] package_id: String,
    #[serde(rename = "providerRecipeID")] provider_recipe_id: String,
    #[serde(rename = "taskRecipeID")] task_recipe_id: String,
    #[serde(rename = "policyProfileID")] policy_profile_id: String,
    positive_threshold: f64, negative_threshold: f64,
    #[serde(rename = "selectedShapeIDs")] selected_shape_ids: Vec<String>,
    selected_predicates: Vec<String>, cases: Vec<Row>,
}
impl Fixture {
    fn load() -> Self {
        serde_json::from_str(include_str!("../../Tests/Conformance/p09_qualification.json")).unwrap()
    }
    fn request(&self, language: &str) -> FactQualificationRequest {
        FactQualificationRequest {
            source: ShapedFactRequest {
                template_ids: None,
                source_access: fact_extraction_kit::FactSourceAccess::LOCAL_ONLY,
                request: FactExtractionRequest {
                    source_id: self.source.source_id.clone(), source_digest: self.source.digest.clone(),
                    source_text: self.source.text.clone(), eligible_source_spans: self.source.eligible_spans.clone(),
                    maximum_facts: 8,
                },
                source_revision: FactSourceRevision {
                    estate_id: self.source.estate_id.clone(), source_id: self.source.source_id.clone(),
                    content_digest: self.source.digest.clone(), context_revision: self.source.context_revision.clone(),
                },
                catalog_id: self.catalog_id.clone(), shape_ids: self.shape_ids.clone(),
                language_hint: Some(language.into()), attribution: Some("user".into()), source_context: Some("current".into()),
                work_budget: FactWorkBudget { maximum_input_tokens: 1024, maximum_chunks: 2, maximum_facts: 8,
                    deadline_unix_milliseconds: None },
            },
            package_id: self.package_id.clone(), provider_recipe_id: self.provider_recipe_id.clone(),
            task_recipe_id: self.task_recipe_id.clone(), catalog_version: self.catalog_version as _,
            catalog_digest: self.catalog_digest.clone(),
        }
    }
    fn policy(&self, row: &Row) -> FactQualificationPolicy {
        FactQualificationPolicy {
            mode: if row.mode == "shadow" { FactQualificationMode::Shadow } else { FactQualificationMode::Filter },
            profile_id: self.policy_profile_id.clone(), qualified_for_filtering: row.qualified,
            languages: vec!["en".into()], positive_threshold: self.positive_threshold,
            negative_threshold: self.negative_threshold,
        }
    }
    fn make_result(&self, request: &FactQualificationRequest, row: &Row,
                   scores: Vec<FactQualificationScore>) -> FactQualificationResult {
        FactQualificationResult {
            input_identity: if row.identity_mutation == "input" { "stale-input".into() } else { request.input_identity() },
            package_id: if row.identity_mutation == "package" { "other-package".into() } else { request.package_id.clone() },
            provider_recipe_id: if row.identity_mutation == "providerRecipe" { "other-recipe".into() } else { request.provider_recipe_id.clone() },
            catalog_id: if row.identity_mutation == "catalogID" { "other-catalog".into() } else { self.catalog_id.clone() },
            catalog_version: (self.catalog_version + usize::from(row.identity_mutation == "catalogVersion")) as _,
            catalog_digest: if row.identity_mutation == "catalogDigest" { "other-digest".into() } else { self.catalog_digest.clone() },
            scores, covered_spans: row.covered_spans.clone(), truncated: row.truncated,
        }
    }
    fn result(&self, row: &Row, request: &FactQualificationRequest) -> Result<FactQualificationResult, FactExtractionError> {
        if let Some(failure) = &row.failure {
            return Err(if failure == "timedOut" { FactExtractionError::TimedOut("fixture".into()) }
                else { FactExtractionError::InferenceFailed("fixture".into()) });
        }
        let mut scores: Vec<_> = self.shape_ids.iter().map(|id| FactQualificationScore {
            shape_id: id.clone(), score: *row.scores.get(id).unwrap_or(&row.default_score),
        }).collect();
        match row.score_mutation.as_str() {
            "reverse" => scores.reverse(),
            "drop_last" => { scores.pop(); },
            "duplicate" => scores.push(FactQualificationScore { shape_id: scores[0].shape_id.clone(), score: scores[0].score }),
            "unknown" => scores[0] = FactQualificationScore { shape_id: "pet_name".into(), score: 0.05 },
            _ => (),
        }
        Ok(self.make_result(request, row, scores))
    }
}
fn disposition(plan: &FactQualificationPlan) -> String {
    serde_json::to_value(&plan.disposition).unwrap().as_str().unwrap().to_string()
}

#[test]
fn one_catalog_supplies_ordered_labels_and_template_predicates() {
    let f = Fixture::load();
    assert_eq!(FactShapeCatalog::CATALOG_ID, f.catalog_id);
    assert_eq!(FactShapeCatalog::VERSION as usize, f.catalog_version);
    assert_eq!(FactShapeCatalog::DIGEST, f.catalog_digest);
    let request = f.request("en");
    assert_eq!(FactShapeCatalog::SHAPES.iter().map(|s| s.id.to_string()).collect::<Vec<_>>(), f.shape_ids);
    assert_eq!(request.labels().iter().map(|l| l.id.clone()).collect::<Vec<_>>(), f.shape_ids);
    assert_eq!(request.labels().iter().map(|l| l.text.clone()).collect::<Vec<_>>(),
        FactShapeCatalog::SHAPES.iter().map(|s| s.criterion.to_string()).collect::<Vec<_>>());
    let row = f.cases.iter().find(|row| row.id == "positive_reordered_labels").unwrap();
    let plan = FactQualificationRouter::plan(&request, f.result(row, &request), &f.policy(row));
    let routed = plan.extraction_request.unwrap();
    assert_eq!(routed.shape_ids, f.selected_shape_ids);
    let predicates: Vec<String> = routed.shape_ids.iter().flat_map(|id|
        FactShapeCatalog::shape(id).unwrap().predicates.iter().map(|s| s.to_string())).collect();
    assert_eq!(predicates, f.selected_predicates);
    assert_eq!(routed.request, request.source.request);
    assert_eq!(routed.source_revision, request.source.source_revision);
    assert_eq!(routed.work_budget, request.source.work_budget);
}

#[test]
fn fixed_23_case_routing_oracle() {
    let f = Fixture::load();
    assert_eq!(f.cases.len(), 23);
    for row in &f.cases {
        let request = f.request(&row.language);
        let plan = FactQualificationRouter::plan(&request, f.result(row, &request), &f.policy(row));
        assert_eq!(disposition(&plan), row.expected_disposition, "{}", row.id);
        assert_eq!(plan.coverage_complete, row.expected_coverage_complete, "{}", row.id);
        if row.expected_route == "none" {
            assert!(plan.extraction_request.is_none(), "{}", row.id);
            assert_eq!(disposition(&plan), "negative");
            assert!(serde_json::from_str::<FactExtractionOutcome>("\"negative\"").is_err());
        } else {
            let routed = plan.extraction_request.expect("extraction required");
            let expected = if row.expected_route == "selected" { &f.selected_shape_ids } else { &f.shape_ids };
            assert_eq!(&routed.shape_ids, expected, "{}", row.id);
            assert_eq!(routed.request, request.source.request);
            assert_eq!(routed.source_revision, request.source.source_revision);
        }
    }
}

#[test]
fn stable_identity_binds_source_context_catalog_package_and_task() {
    let f = Fixture::load();
    let base = f.request("en").input_identity();
    assert!(!base.is_empty());
    assert_eq!(base, f.request("en").input_identity());
    let mut variants = Vec::new();
    let mut r = f.request("en"); r.source.request.source_digest = "d".repeat(64);
    r.source.source_revision.content_digest = r.source.request.source_digest.clone(); variants.push(r);
    let mut r = f.request("en"); r.source.source_revision.context_revision = "8".into(); variants.push(r);
    variants.push(f.request("fr"));
    let mut r = f.request("en"); r.package_id = "b".repeat(64); variants.push(r);
    let mut r = f.request("en"); r.provider_recipe_id = "p09-test-classifier-v2".into(); variants.push(r);
    let mut r = f.request("en"); r.task_recipe_id = "fact-qualification-refinement-v1".into(); variants.push(r);
    let mut r = f.request("en"); r.catalog_version += 1; variants.push(r);
    let mut r = f.request("en"); r.catalog_digest = "c".repeat(64); variants.push(r);
    let identities: HashSet<_> = variants.iter().map(|r| r.input_identity()).collect();
    assert_eq!(identities.len(), variants.len());
    assert!(identities.iter().all(|id| id != &base));
}

#[test]
fn invalid_scores_never_become_negative_skips() {
    let f = Fixture::load(); let request = f.request("en");
    let row = f.cases.iter().find(|row| row.id == "qualified_full_negative").unwrap();
    for invalid in [f64::NAN, f64::INFINITY, -0.01, 1.01] {
        let scores = f.shape_ids.iter().enumerate().map(|(i, id)| FactQualificationScore {
            shape_id: id.clone(), score: if i == 0 { invalid } else { 0.05 },
        }).collect();
        let plan = FactQualificationRouter::plan(&request, Ok(f.make_result(&request, row, scores)), &f.policy(row));
        assert_ne!(disposition(&plan), "negative");
        assert!(!plan.coverage_complete);
        assert_eq!(plan.extraction_request.unwrap().shape_ids, f.shape_ids);
    }
}
