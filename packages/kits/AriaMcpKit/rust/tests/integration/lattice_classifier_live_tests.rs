// codechi:test rit
use aria_mcp::child_launch_test_seams::{hold_for_receipt_sampling, lattice_scorer_build_in_process};
use lattice_lib::lattice_scoring::{LatticeScoreDisposition, LatticeScoreRequest};

#[test]
#[ignore = "requires an installed FGZ classifier, MOOT_CLASSIFIER_SETTINGS and ORT_DYLIB_PATH"]
fn native_configured_classifier_scores_texts() {
    let directory = std::path::PathBuf::from(std::env::var_os("MOOT_CLASSIFIER_SETTINGS")
        .filter(|value| !value.is_empty()).expect("settings directory"));
    std::env::var_os("ORT_DYLIB_PATH").filter(|value| !value.is_empty()).expect("ONNX Runtime library");
    let activation = lattice_scorer_build_in_process(&directory).expect("configured classifier");
    let current = activation.catalog.labels.first().expect("catalog label").code.clone();
    let texts = ["Alice was born in 1990 in Lyon and moved to Toronto in 2015.",
        "The patient should not take more than 25 mg before breakfast.",
        "Our quarterly revenue rose 12 percent on strong cloud sales."];
    let mut scored = 0;
    for (index, text) in texts.iter().enumerate() {
        let request = LatticeScoreRequest::new(&format!("live-{index}"), text, &current,
            activation.catalog.clone(), 3, activation.catalog.labels.len());
        let result = activation.scorer.score(&request).expect("classifier score");
        if result.disposition == LatticeScoreDisposition::Scored { scored += 1; }
    }
    assert_eq!(scored, texts.len());
    eprintln!("LATTICE_CLASSIFIER_LIVE scored={scored}");
    hold_for_receipt_sampling();
}
