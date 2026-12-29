use super::fact_finder_package_integration::{package, package_vector, stub};
use fact_extraction_kit::{FactExtractionError, FactTemplateSelector};
use fact_extraction_kit_providers::{FactFinderPackage, FactFinderSelector};
use std::{collections::BTreeMap, sync::Arc};

#[test]
fn span_budget_2046_package_splits() {
    let vector = package_vector();
    let item = vector["cases"].as_array().unwrap().iter().find(|case| case["name"] == "span_budget_2046").unwrap();
    let dir = package(item["edits"].as_array().unwrap(), "gliclass-onnx");
    let package = FactFinderPackage::load(dir.path(), None).unwrap();
    assert_eq!(package.span_budget, 2046);
    let budget = package.span_budget;
    let finders = FactFinderSelector::new(package, stub(BTreeMap::new(), Arc::default())).unwrap();
    for count in [1000, 510] {
        let text = vec!["age"; count].join(" ");
        let spans = finders.split(&text, budget).unwrap();
        assert_eq!(spans.len(), 1);
        let span = &spans[0];
        assert_eq!(span.text, text);
        assert_eq!(span.start_scalar, 0);
        assert_eq!(span.end_scalar, text.chars().count());
        let content_tokens = span.text.split(' ').count();
        assert_eq!(content_tokens, count);
    }
    assert_eq!(finders.split("age", 2047).unwrap_err(),
        FactExtractionError::InvalidRequest("invalid selector token budget".into()));
}
