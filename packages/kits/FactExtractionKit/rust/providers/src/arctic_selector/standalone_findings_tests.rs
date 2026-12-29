// codechi:test zut
use super::*;

#[test]
fn standalone_findings_without_a_threshold_keeps_categories_at_one_half() {
    let rows: [(&str, Option<f64>, Vec<FactTemplateFinding>); 2] = [
        ("no threshold: 0.5 kept, 0.49 dropped", None,
            vec![FactTemplateFinding { template: "age".into(), variant: None, confidence: 0.5 }]),
        ("threshold 0.6 drops both", Some(0.6), vec![]),
    ];
    let categories = BTreeMap::from([("age".to_string(), 0.5), ("birthday".to_string(), 0.49)]);
    for (case, threshold, expected) in rows {
        assert_eq!(standalone_findings(&categories, &BTreeMap::new(), threshold, None), Ok(expected), "{case}");
    }
}
