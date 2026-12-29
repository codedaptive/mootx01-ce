use crate::scratch::ScratchDir;
use fact_extraction_kit::{FactExtractionError, FactSpanListSelector, FactTemplateFinding};
use fact_extraction_kit_providers::test_support::OnnxSelectorFolder;
use fact_extraction_kit_providers::{onnx_arctic_selector_files, OnnxArcticSelector};
use model_runtime_kit::RuntimeFailure;
use std::collections::BTreeMap;

const SOURCE: &str = "Alice was born in 1990 in Lyon. She moved to Toronto in 2015.";

fn ort_library() -> Option<std::ffi::OsString> {
    std::env::var_os(onnx_runtime_lib::LIBRARY_PATH_ENVIRONMENT_KEY).filter(|path| !path.is_empty())
}

#[test]
fn an_onnx_selector_folder_honours_the_selector_contract() {
    if crate::reexec::run_in_child() {
        if ort_library().is_none() {
            println!("skip an_onnx_selector_folder_honours_the_selector_contract loaded half: ORT_DYLIB_PATH unset");
        }
        return;
    }
    let scratch = ScratchDir::new("onnx-arctic-selector-contract");
    let directory = scratch.path();
    let digest = OnnxSelectorFolder::default().write(directory);
    assert_eq!(onnx_arctic_selector_files(directory, &digest), Ok(vec![
        "selector_manifest.json".to_string(), "templates/age.json".into(), "templates/birthday.json".into(),
        "vocab.txt".into(), "model.onnx".into(), "selector.weights".into(), "model.onnx.export-receipt.json".into(),
    ]));
    let Some(library) = ort_library() else {
        assert_eq!(OnnxArcticSelector::load(directory, &digest).err(), Some(RuntimeFailure::UnavailableBackend));
        return;
    };
    onnx_runtime_lib::initialize(Some(std::path::Path::new(&library))).expect("ORT_DYLIB_PATH must initialize");
    let selector = OnnxArcticSelector::load(directory, &digest).expect("selector");
    let words = |count: usize| vec!["the"; count].join(" ");
    assert_eq!(selector.check_source_window(&words(510)), Ok(()), "source plus [CLS] and [SEP] fits the 512-token window");
    assert_eq!(selector.check_source_window(&words(511)),
        Err(FactExtractionError::InvalidRequest("selector source exceeds 512 tokens".into())), "one id over the 512-token window");
    let finding = |template: &str, confidence: f64| FactTemplateFinding { template: template.into(), variant: None, confidence };
    let rows = [
        ("birthday below 0.5", [0.75, 0.25], vec![finding("age", 0.75)]),
        ("age at 0.5, birthday above", [0.5, 0.8], vec![finding("birthday", 0.8), finding("age", 0.5)]),
    ];
    for (case, [age, birthday], expected) in rows {
        let categories = BTreeMap::from([("age".to_string(), age), ("birthday".to_string(), birthday)]);
        assert_eq!(selector.findings(&categories, &BTreeMap::new()), Ok(expected), "{case}");
    }
    assert_eq!(FactSpanListSelector::split(&selector, SOURCE, 100).expect("split").len(), 1, "SOURCE fits one span at 100");
    let spans = FactSpanListSelector::split(&selector, SOURCE, 8).expect("split");
    assert!(spans.len() >= 2, "SOURCE splits into more than one span at limit 8: {spans:?}");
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
