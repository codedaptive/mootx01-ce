// codechi:test rit
//! Contract 2.0.0 C5 v2: `SelectedTinyFactExtractor::render` reproduces
//! the reference generator, `shared/common/tiny_prompt.py` `render`, byte for byte for every templates-v4
//! template on three spans (non-ASCII text, code, a long span). The vector is
//! `Tests/Conformance/tiny_prompt_v2.json`, written by `tiny_prompt_v2.py` from
//! the lab code; the Swift twin is `TinyPromptV2ConformanceTests`.
use fact_extraction_kit::*;
use fact_extraction_kit_providers::SelectedTinyFactExtractor;
use serde_json::Value;
use std::{collections::BTreeMap, path::Path};

#[test]
fn every_template_renders_the_lab_prompt() {
    let conformance = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Tests/Conformance");
    let vector: Value = serde_json::from_slice(&std::fs::read(conformance.join("tiny_prompt_v2.json")).unwrap()).unwrap();
    let library = FactTemplateLibrary::load(
        &conformance.join(vector["templates_directory"].as_str().unwrap()),
        "tiny-prompt-v2".into(),
    )
    .unwrap();
    let spans: BTreeMap<&str, (&str, &str)> = vector["spans"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| (s["name"].as_str().unwrap(), (s["text"].as_str().unwrap(), s["prefix"].as_str().unwrap())))
        .collect();
    let cases = vector["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 120);
    // Every template in the library has cases, as the Swift twin checks.
    let covered: std::collections::BTreeSet<&str> = cases.iter().map(|c| c["template"].as_str().unwrap()).collect();
    assert_eq!(covered, library.templates.keys().map(String::as_str).collect());
    for case in cases {
        let template = case["template"].as_str().unwrap();
        let (text, prefix) = spans[case["span"].as_str().unwrap()];
        let selection = FactTemplateSelection { template: template.into(), variant: None };
        let prompt = SelectedTinyFactExtractor::render(&library, &selection, text).unwrap();
        assert_eq!(prompt, case["prompt"].as_str().unwrap(), "{template} on {}", case["span"]);
        // Every entry on a span shares the span-only prefix a runtime can keep.
        assert!(prompt.starts_with(prefix), "{template} on {}", case["span"]);
    }
}
