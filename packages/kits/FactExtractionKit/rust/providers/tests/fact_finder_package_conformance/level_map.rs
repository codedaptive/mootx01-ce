// codechi:test rit
use fact_extraction_kit::{
    FactFinderMember, FactRoutedFinding, FactRouterThresholdMode, FactTemplateFinding, FactTemplateSelector,
};
use fact_extraction_kit_providers::{FactFinderPackage, FactFinderSelector};
use model_runtime_kit::{ClassificationRequest, RuntimeClassification, RuntimeScore};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

use super::support::{package, package_vector};

type Seen = Arc<Mutex<Vec<(String, FactFinderMember, ClassificationRequest)>>>;
type Table = BTreeMap<&'static str, BTreeMap<&'static str, BTreeMap<&'static str, f64>>>;

/// Answers each member request from fixed probabilities per span and records
/// it: `values[member][span text][template]`.
fn stub(values: Table, seen: Seen) -> FactFinderSelectorClassify {
    Arc::new(move |member: &str, kind: FactFinderMember, request: &ClassificationRequest| {
        seen.lock().unwrap().push((member.into(), kind, request.clone()));
        let table = &values[member][request.text.as_str()];
        let scores = request
            .labels
            .iter()
            .map(|label| {
                let template = if kind == FactFinderMember::Arctic {
                    serde_json::from_str::<(String, String)>(&label.id).unwrap().1
                } else {
                    label.id.clone()
                };
                RuntimeScore { label_id: label.id.clone(), value: table[template.as_str()] }
            })
            .collect::<Vec<_>>();
        Ok(RuntimeClassification { request_id: request.request_id, covered_labels: scores.len(), scores, truncated: false })
    })
}
type FactFinderSelectorClassify = Arc<fact_extraction_kit_providers::fact_finders::FinderClassify>;

/// The record the level-map test feeds: `values[member][span text][template]`.
fn record_values() -> Table {
    let b = "age two";
    let a = "x <<EOF age";
    let span = |pairs: &[(&'static str, f64)]| pairs.iter().copied().collect::<BTreeMap<_, _>>();
    BTreeMap::from([
        ("fact_gliclass_plain_s42", BTreeMap::from([("x < <EOF age", span(&[("event", 0.25), ("purchase", 0.0)])),
            (b, span(&[("event", 0.125), ("purchase", 0.0)]))])),
        ("fact_arctic_plain_s42", BTreeMap::from([(a, span(&[("event", 0.0), ("purchase", 0.25)])),
            (b, span(&[("event", 0.9375), ("purchase", 0.25)]))])),
        ("factoid_gliclass_plain_s42", BTreeMap::from([("x < <EOF age", span(&[("age", 0.25), ("birthday", 0.75)])),
            (b, span(&[("age", 0.75), ("birthday", 0.75)]))])),
        ("factoid_gliclass_plain_s43", BTreeMap::from([("x < <EOF age", span(&[("age", 0.25), ("birthday", 0.75)])),
            (b, span(&[("age", 0.25), ("birthday", 0.75)]))])),
        ("factoid_arctic_plain_s42", BTreeMap::from([(a, span(&[("age", 0.875), ("birthday", 0.0)])),
            (b, span(&[("age", 0.0), ("birthday", 0.0)]))])),
    ])
}

/// Swift: `theLevelMapRoutesARecord`.
#[test]
fn a_pinned_level_map_routes_a_kind_by_its_rule_falls_back_looser_and_is_not_applied_in_curves_mode() {
    let cases = package_vector()["cases"].as_array().unwrap().clone();
    let edits = cases.iter().find(|c| c["name"] == "level_map_pinned").unwrap()["edits"].as_array().unwrap().clone();
    let dir = package(&edits, "gliclass-onnx");
    let spans = ["x <<EOF age".to_string(), "age two".to_string()];
    let route = |package: FactFinderPackage| {
        FactFinderSelector::new(package, stub(record_values(), Arc::default())).unwrap().find(&spans).unwrap()
    };
    let entry = |span: usize, template: &str, confidence: f64| FactRoutedFinding {
        span,
        finding: FactTemplateFinding { template: template.into(), variant: None, confidence },
    };
    // age's rule: strong factoid_arctic_plain at tA 140, bA 100, weak factoid_gliclass_plain at tB 130. Arctic's
    // 0.875 on span 0 (byte 159) passes alone; the GLiClass mean 0.5 (byte 128) is under its tB: bin 2 on
    // Arctic's best span, with Arctic's probability.
    let package = FactFinderPackage::load(dir.path(), None).unwrap();
    assert_eq!(package.quality_level_identity(), "");
    assert_eq!(route(package.clone()), [entry(0, "event", 0.25), entry(0, "age", 0.875), entry(0, "birthday", 0.75)]);
    let levels = |pairs: &[(&str, u8)]| pairs.iter().map(|(k, l)| (k.to_string(), *l)).collect::<BTreeMap<_, _>>();
    // Asking 95 falls back to 90: the same rule, reported, and the identity does not move.
    let strict = package.clone().with_quality_levels(&levels(&[("age", 95)])).unwrap();
    assert_eq!(strict.quality_level_report(),
        "fallback age 95 -> 90, birthday 90 -> bins cut, event 90 -> bins cut, purchase 90 -> bins cut");
    assert_eq!(strict.quality_level_identity(), "");
    // 75 has no rule and nothing looser does: the bins cut, as with no map (bin 1 on the trusted span 1).
    let loose = package.clone().with_quality_levels(&levels(&[("age", 75)])).unwrap();
    assert!(loose.quality_level_report().starts_with("fallback age 75 -> bins cut, "));
    assert_eq!(loose.quality_level_identity(), "age=bins");
    assert_eq!(loose.clone().with_quality_levels(&BTreeMap::new()).unwrap().finders[1].router, package.finders[1].router);
    assert_eq!(route(loose), [entry(0, "event", 0.25), entry(1, "age", 0.5), entry(0, "birthday", 0.75)]);
    // Curves mode reads no level rule.
    let curves = FactFinderPackage::load(dir.path(), Some(FactRouterThresholdMode::Curves))
        .unwrap()
        .with_quality_levels(&levels(&[("age", 80)]))
        .unwrap();
    assert_eq!(curves.quality_level_report(), "not applied (curves mode)");
    assert_eq!(curves.quality_level_identity(), "");
    assert!(curves.finders[1].router.level_rules.is_empty());
    assert_eq!(curves.finders[1].router.trusted["age"], "factoid_gliclass_plain");
}
