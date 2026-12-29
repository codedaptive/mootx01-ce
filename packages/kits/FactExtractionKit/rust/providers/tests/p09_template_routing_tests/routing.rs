// codechi:test rit
use fact_extraction_kit::*;
use fact_extraction_kit_providers::tiny_fact_template_adapter::TinyFactTemplateAdapter;
use serde_json::{Map, Value};
use std::collections::BTreeSet;

// Pure provider rendering: no backend, model package, worker or native inference.
#[test]
fn actual_tiny_template_follows_selected_shapes_and_full_catalog_fallback() {
    let f: Value = serde_json::from_str(include_str!("../../../../Tests/Conformance/p09_qualification.json")).unwrap();
    let s = &f["source"];
    let text = |value: &Value| value.as_str().unwrap().to_owned();
    let shape_ids: Vec<String> = serde_json::from_value(f["shapeIDs"].clone()).unwrap();
    let request = FactQualificationRequest {
        source: ShapedFactRequest {
                template_ids: None,
                source_access: fact_extraction_kit::FactSourceAccess::LOCAL_ONLY,
            request: FactExtractionRequest {
                source_id: text(&s["sourceID"]), source_digest: text(&s["digest"]), source_text: text(&s["text"]),
                eligible_source_spans: serde_json::from_value(s["eligibleSpans"].clone()).unwrap(), maximum_facts: 8,
            },
            source_revision: FactSourceRevision {
                estate_id: text(&s["estateID"]), source_id: text(&s["sourceID"]),
                content_digest: text(&s["digest"]), context_revision: text(&s["contextRevision"]),
            },
            catalog_id: text(&f["catalogID"]), shape_ids: shape_ids.clone(), language_hint: Some("en".into()),
            attribution: Some("user".into()), source_context: Some("current".into()),
            work_budget: FactWorkBudget { maximum_input_tokens: 1024, maximum_chunks: 2, maximum_facts: 8,
                deadline_unix_milliseconds: None },
        },
        package_id: text(&f["packageID"]), provider_recipe_id: text(&f["providerRecipeID"]),
        task_recipe_id: text(&f["taskRecipeID"]), catalog_version: f["catalogVersion"].as_u64().unwrap() as _,
        catalog_digest: text(&f["catalogDigest"]),
    };
    let policy = FactQualificationPolicy { mode: FactQualificationMode::Filter,
        profile_id: text(&f["policyProfileID"]), qualified_for_filtering: true, languages: vec!["en".into()],
        positive_threshold: f["positiveThreshold"].as_f64().unwrap(), negative_threshold: f["negativeThreshold"].as_f64().unwrap() };
    let positive = FactQualificationResult {
        input_identity: request.input_identity(), package_id: request.package_id.clone(),
        provider_recipe_id: request.provider_recipe_id.clone(), catalog_id: request.source.catalog_id.clone(),
        catalog_version: request.catalog_version, catalog_digest: request.catalog_digest.clone(),
        scores: shape_ids.iter().rev().map(|id| FactQualificationScore { shape_id: id.clone(),
            score: match id.as_str() { "birthday" => 0.95, "work" => 0.9, _ => 0.05 } }).collect(),
        covered_spans: request.source.request.eligible_source_spans.clone(), truncated: false,
    };
    let all_predicates: BTreeSet<String> = FactShapeCatalog::SHAPES.iter()
        .flat_map(|shape| shape.predicates.iter().map(|p| p.to_string())).collect();
    let selected: BTreeSet<String> = serde_json::from_value(f["selectedPredicates"].clone()).unwrap();
    for (result, expected) in [(Ok(positive), &selected),
        (Err(FactExtractionError::InferenceFailed("fixture".into())), &all_predicates)] {
        let plan = FactQualificationRouter::plan(&request, result, &policy);
        let routed = plan.extraction_request.expect("selected or fallback extraction request");
        let rendered = TinyFactTemplateAdapter::render(&routed).unwrap();
        assert!(rendered.starts_with("<|input|>\n### Template:\n"));
        let schema = output_schema(&rendered);
        for rows in schema.values() {
            assert!(rows[0].as_object().unwrap().values().all(|value| value.as_str() == Some("")));
            assert_eq!(rows[0].as_object().unwrap().len(),2);
        }
        assert_eq!(&schema.keys().cloned().collect::<BTreeSet<_>>(), expected);
        assert!(rendered.ends_with(&format!("{}\n\n<|output|>", request.source.request.source_text)));
    }
    let mut all = request.source;
    all.shape_ids.clear();
    let schema = output_schema(&TinyFactTemplateAdapter::render(&all).unwrap());
    assert_eq!(schema.keys().cloned().collect::<BTreeSet<_>>(), all_predicates);
}

fn output_schema(rendered: &str) -> Map<String, Value> {
    let after = rendered.split_once("### Template:\n").expect("schema header").1;
    let (json, _) = after.split_once("\n### Text:").expect("rules header");
    let native:Map<String,Value>=serde_json::from_str(json).expect("template is a JSON object");
    let fixture:Value=serde_json::from_str(include_str!("../../../../Tests/Conformance/native_fact_values_v2.json")).unwrap();
    let aliases=fixture["topicAliases"].as_object().unwrap();
    native.into_iter().map(|(key,value)| {
        let canonical=aliases.iter().find(|(_,alias)|alias.as_str()==Some(key.as_str())).map(|(name,_)|name.clone()).unwrap_or(key);
        (canonical,value)
    }).collect()
}
