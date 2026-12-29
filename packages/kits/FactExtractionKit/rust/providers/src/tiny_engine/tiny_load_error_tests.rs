// codechi:test rit
use super::*;
use EngineRefusalRule::{FallBack, Wait};

#[test]
fn tiny_load_error_reports_a_refusal_under_the_wait_rule() {
    let refused = ModelHostError::EngineRefused {
        model: "nuextract".into(),
        reason: "the engine refusal rule stopped this load: the Neural Engine refused it, or refused a model earlier in this process".into(),
    };
    let rows = [
        ("wait: a refusal is an engine refusal", WalkFailure::Refused("decode_b.onnx on neural-engine".into()), Wait, refused),
        ("fall back: a refusal is a failure with its reason", WalkFailure::Refused("decode_b.onnx on neural-engine".into()), FallBack,
            ModelHostError::Failed("decode_b.onnx on neural-engine".into())),
        ("a failed rung is a failure with its runtime failure", WalkFailure::Failed(RuntimeFailure::AssetMismatch), Wait,
            ModelHostError::Failed("assetMismatch".into())),
        ("no rung is a failure with the walk's reasons", WalkFailure::NoRung("cpu: no cpu provider".into()), FallBack,
            ModelHostError::Failed("cpu: no cpu provider".into())),
    ];
    for (name, failure, rule, expected) in rows {
        assert_eq!(tiny_load_error(failure, rule), expected, "{name}");
    }
}
