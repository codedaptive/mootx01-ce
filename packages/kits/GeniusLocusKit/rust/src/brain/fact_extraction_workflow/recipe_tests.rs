// codechi:test rit
// The extraction recipe id's injective encoding: the shared fixture
// `P14-fact-workflow-recipe.json` pins the bytes each port writes over one set
// of inputs, and the collision groups it lists must give distinct ids.

use fact_extraction_kit::{
    FactExtractionError as Error, FactExtractorModelSpec, FactQualificationPolicy, FactQualifier,
    FactShapeCapability,
};

use super::{workflow_recipe, workflow_recipe_source, RecipeIdentity};
use crate::derivations::DerivationIdentity;
use fact_extraction_kit::{FactExtractorKind, FactQualificationMode, FactQualificationRequest, FactQualificationResult};
use serde_json::Value;

struct FixtureQualifier { package: String, provider: String, task: String, execution: Option<String>, catalog: Option<String> }
impl FactQualifier for FixtureQualifier {
    fn execution_identity(&self) -> Option<String> { self.execution.clone() }
    fn package_id(&self) -> &str { &self.package }
    fn provider_recipe_id(&self) -> &str { &self.provider }
    fn task_recipe_id(&self) -> &str { &self.task }
    fn template_catalog_id(&self) -> Option<&str> { self.catalog.as_deref() }
    fn qualify(&self, _: &FactQualificationRequest) -> Result<FactQualificationResult, Error> {
        panic!("the recipe id never runs the qualifier")
    }
}
fn text(v: &Value) -> Option<String> { v.as_str().map(str::to_string) }

#[test]
fn schema_version_changes_workflow_recipe_identity() {
    let mut spec = FactExtractorModelSpec {
        provider_id: "provider".into(), model_id: "model".into(),
        model_version: "1".into(), schema_version: "schema-1".into(),
        extractor_kind: FactExtractorKind::SpecializedModel,
        maximum_input_characters: 1024, maximum_facts_per_source: 8,
    };
    let identity = RecipeIdentity { execution: None, capabilities: None,
        qualifier: None, policy: None, language_hint: None };
    let original = workflow_recipe("base", &spec, &identity);
    assert_eq!(original, workflow_recipe("base", &spec, &identity));
    spec.schema_version = "schema-2".into();
    assert_ne!(original, workflow_recipe("base", &spec, &identity));
}

#[test]
fn fact_workflow_recipe_fixture() {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../../Tests/Fixtures/adr032033/P14-fact-workflow-recipe.json")).unwrap();
    let cases = fixture["cases"].as_array().unwrap();
    let groups = fixture["collisionGroups"].as_array().unwrap();
    assert!(cases.len() >= 16 && groups.len() >= 4);
    let mut digests = std::collections::BTreeMap::new();
    let mut seen = std::collections::BTreeSet::new();
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let s = &case["spec"];
        let spec = FactExtractorModelSpec { provider_id: text(&s["providerId"]).unwrap(),
            model_id: text(&s["modelId"]).unwrap(), model_version: text(&s["modelVersion"]).unwrap(),
            schema_version: text(&s["schemaVersion"]).unwrap(), extractor_kind: FactExtractorKind::SpecializedModel,
            maximum_input_characters: s["maximumInputCharacters"].as_u64().unwrap() as usize,
            maximum_facts_per_source: s["maximumFactsPerSource"].as_u64().unwrap() as usize };
        let qualifier = (!case["qualifier"].is_null()).then(|| { let q = &case["qualifier"]; FixtureQualifier {
            package: text(&q["packageId"]).unwrap(), provider: text(&q["providerRecipeId"]).unwrap(),
            task: text(&q["taskRecipeId"]).unwrap(), execution: text(&q["executionIdentity"]),
            catalog: text(&q["templateCatalogId"]) } });
        let policy = (!case["policy"].is_null()).then(|| { let p = &case["policy"]; FactQualificationPolicy {
            mode: if p["mode"] == "shadow" { FactQualificationMode::Shadow } else { FactQualificationMode::Filter },
            profile_id: text(&p["profileId"]).unwrap(), qualified_for_filtering: p["qualifiedForFiltering"].as_bool().unwrap(),
            languages: p["languages"].as_array().unwrap().iter().map(|l| text(l).unwrap()).collect(),
            positive_threshold: p["positiveThreshold"].as_f64().unwrap(),
            negative_threshold: p["negativeThreshold"].as_f64().unwrap() } });
        let capabilities = (!case["capabilities"].is_null())
            .then(|| serde_json::from_value::<Vec<FactShapeCapability>>(case["capabilities"].clone()).unwrap());
        let hint = text(&case["languageHint"]);
        let identity = RecipeIdentity { execution: text(&case["executionIdentity"]), capabilities,
            qualifier: qualifier.as_ref().map(|q| q as &dyn FactQualifier), policy: policy.as_ref(),
            language_hint: hint.as_deref() };
        let bytes = workflow_recipe_source(&spec, &identity);
        assert_eq!(String::from_utf8(bytes.clone()).unwrap(), case["rustSource"].as_str().unwrap(), "{name}");
        let digest = case["rustDigest"].as_str().unwrap();
        assert_eq!(DerivationIdentity::raw_digest(&bytes), digest, "{name}");
        assert_eq!(workflow_recipe("base", &spec, &identity), format!("base|fact-workflow-v2|{digest}"), "{name}");
        // Re-wrapping an id keeps it (`activate_fact_qualifier` passes one back).
        assert_eq!(workflow_recipe(&format!("base|fact-workflow-v2|{digest}"), &spec, &identity),
            format!("base|fact-workflow-v2|{digest}"), "{name}");
        digests.insert(name.to_string(), digest.to_string());
        match case["sameAs"].as_str() {
            Some(same) => assert_eq!(digests.get(same).map(String::as_str), Some(digest), "{name} equals {same}"),
            None => assert!(seen.insert(digest.to_string()), "{name}: two cases share an id"),
        }
    }
    for group in groups {
        let ids: std::collections::BTreeSet<_> = group.as_array().unwrap().iter()
            .map(|n| digests[n.as_str().unwrap()].clone()).collect();
        assert_eq!(ids.len(), group.as_array().unwrap().len(), "{group} collide");
    }
}
