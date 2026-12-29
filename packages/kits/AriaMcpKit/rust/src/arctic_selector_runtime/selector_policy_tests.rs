// codechi:test rit
use super::SelectorPolicy;
use crate::test_scratch::ScratchDir;
use fact_extraction_kit::{FactExtractionError, FactTemplateFinding};
use fact_extraction_kit_providers::test_support::{OnnxSelectorFolder, StandaloneSelectorStandIn};
use std::collections::BTreeMap;

const SOURCE: &str = "Alice was born in 1990 in Lyon. She moved to Toronto in 2015.";

fn honours_the_selector_contract(policy: &dyn SelectorPolicy) {
    let words = |count: usize| vec!["the"; count].join(" ");
    assert_eq!(policy.check_source_window(&words(510)), Ok(()), "[CLS], 510 ids and [SEP] fill the window");
    assert_eq!(policy.check_source_window(&words(511)),
        Err(FactExtractionError::InvalidRequest("selector source exceeds 512 tokens".into())), "513 ids");
    let categories = BTreeMap::from([("age".to_string(), 0.9), ("birthday".to_string(), 0.1)]);
    assert_eq!(policy.findings(&categories, &BTreeMap::new()),
        Ok(vec![FactTemplateFinding { template: "age".into(), variant: None, confidence: 0.9 }]));
    assert_eq!(policy.split(SOURCE, 100).expect("split").len(), 1, "SOURCE fits one span at 100");
    let spans = policy.split(SOURCE, 8).expect("split");
    assert!(spans.len() >= 2, "SOURCE is more than 8 tokens: {spans:?}");
    let scalars: Vec<char> = SOURCE.chars().collect();
    for span in &spans {
        assert_eq!(span.text, scalars[span.start_scalar..span.end_scalar].iter().collect::<String>(), "{span:?}");
    }
    assert_eq!(spans.iter().map(|span| span.text.as_str()).collect::<String>(), SOURCE);
    let bounds: Vec<(usize, usize)> = spans.iter().map(|span| (span.start_scalar, span.end_scalar)).collect();
    assert_eq!(bounds.first().map(|bound| bound.0), Some(0));
    assert_eq!(bounds.last().map(|bound| bound.1), Some(SOURCE.chars().count()));
    assert!(bounds.windows(2).all(|pair| pair[0].1 == pair[1].0), "{bounds:?}");
}

#[test]
fn the_standalone_selector_stand_in_honours_the_selector_contract() {
    let dir = ScratchDir::new("selector-policy");
    OnnxSelectorFolder::default().write(dir.path());
    honours_the_selector_contract(&StandaloneSelectorStandIn::new(&dir.join("vocab.txt"), None, None).unwrap());
}
