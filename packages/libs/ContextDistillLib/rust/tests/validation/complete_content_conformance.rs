use context_distill_lib::complete_content::{CompleteContentReducer, CompleteContentResult, ReferenceExpansionLimits};
use context_distill_lib::digest::estimate_tokens;

/// Measures: the complete-form v6 result against the Python goldens, 30 vectors
/// (15 sources, each under the utf8 and estimate counters).
/// Threshold: every vector equal, 0 mismatches.
/// Source: Tests/ContextDistillLibTests/Vectors/complete-form-v6.json;
/// docs/reference/CONTEXTDISTILLLIB_SPEC.md:202 (C-1).
#[test]
fn complete_form_v6_shared_python_goldens() {
    let document: serde_json::Value = serde_json::from_str(include_str!(
        "../../../Tests/ContextDistillLibTests/Vectors/complete-form-v6.json"
    ))
    .unwrap();
    for vector in document["vectors"].as_array().unwrap() {
        let source = vector["source"].as_str().unwrap();
        let count = |s: &str| {
            if vector["counter"] == "utf8" {
                s.len() as u64
            } else {
                estimate_tokens(s)
            }
        };
        let got = CompleteContentReducer::distill(source, ReferenceExpansionLimits::new(8_388_608, 64), count).unwrap();
        let expected: CompleteContentResult = serde_json::from_value(vector.clone()).unwrap();
        assert_eq!(got, expected, "{} / {}", vector["name"], vector["counter"]);
        assert!(got.output_tokens <= got.original_tokens);
        assert_eq!(CompleteContentReducer::distill(source, ReferenceExpansionLimits::new(8_388_608, 64), count).unwrap(), got);
    }
}
