use fact_extraction_kit::{
    FactExtractionError, FactRoutedFinding, FactRouterThresholdMode, FactSelectorPass, FactTemplateFinding,
    FactTemplateSelector,
};
use fact_extraction_kit_providers::{FactFinderPackage, FactFinderSelector};
use model_runtime_kit::RuntimeLabel;
use std::{collections::BTreeMap, sync::Arc};

use super::support::{package, stub, Seen, Table};

#[test]
fn each_seed_member_is_one_pass_over_the_record_and_the_router_routes_the_record() {
    let dir = package(&[], "gliclass-onnx");
    let package = FactFinderPackage::load(dir.path(), None).unwrap();
    assert_eq!(package.router.mode, FactRouterThresholdMode::Bins);
    // Every cut is byte 128, the byte of 0.5; every template trusts its finder's GLiClass variant.
    // fact: event, the trusted variant 0.25 / 0.125 (below), Arctic 0.9375 on span 1: bin 3 on the trusted
    // best span 0; purchase: nothing passes. factoid: age, the trusted seed mean (0.25, 0.5) passes on
    // span 1 and Arctic 0.875 agrees: bin 1; birthday, the trusted 0.75 alone (span 0 first on the tie): bin 2.
    let (a, b) = ("x <<EOF age", "age two");
    let span = |pairs: &[(&'static str, f64)]| pairs.iter().copied().collect::<BTreeMap<_, _>>();
    let values: Table = BTreeMap::from([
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
    ]);
    let seen: Seen = Arc::default();
    let finders = FactFinderSelector::new(package, stub(values, seen.clone())).unwrap();
    assert_eq!(finders.find_passes(), 5);
    let routed = finders.find(&[a.to_string(), b.to_string()]).unwrap();
    let entry = |span: usize, template: &str, confidence: f64| FactRoutedFinding {
        span,
        finding: FactTemplateFinding { template: template.into(), variant: None, confidence },
    };
    assert_eq!(routed, [entry(0, "event", 0.25), entry(1, "age", 0.5), entry(0, "birthday", 0.75)]);
    let seen = seen.lock().unwrap();
    // Pass by pass: each member reads both spans before the next member runs.
    let order: Vec<&str> = seen.iter().map(|(m, _, _)| m.as_str()).collect();
    assert_eq!(order, ["fact_gliclass_plain_s42", "fact_gliclass_plain_s42", "fact_arctic_plain_s42",
        "fact_arctic_plain_s42", "factoid_gliclass_plain_s42", "factoid_gliclass_plain_s42",
        "factoid_gliclass_plain_s43", "factoid_gliclass_plain_s43", "factoid_arctic_plain_s42", "factoid_arctic_plain_s42"]);
    // GLiClass reads the rewritten span over the label texts in canonical order; Arctic the span as written.
    assert_eq!(seen[4].2.text, "x < <EOF age");
    assert_eq!(
        seen[4].2.labels,
        [
            RuntimeLabel { id: "age".into(), text: "age: the stated age of a person in years".into() },
            RuntimeLabel { id: "birthday".into(), text: "birthday: the date of a person's birthday".into() },
        ]
    );
    assert_eq!(seen[8].2.text, a);
    let ids: Vec<&str> = seen[8].2.labels.iter().map(|l| l.id.as_str()).collect();
    assert_eq!(ids, [r#"["categories","birthday"]"#, r#"["categories","age"]"#]);
    // A pass list that is not one probability pass per member over every span is refused.
    assert_eq!(
        finders.route(&[a.to_string()], &[FactSelectorPass::Lists(vec![vec![]])]).unwrap_err(),
        FactExtractionError::InvalidRequest("selector pass contract mismatch".into())
    );
    let spans = finders.split("age. age", 510).unwrap();
    assert_eq!(spans.iter().map(|s| s.text.as_str()).collect::<String>(), "age. age");
}
