// codechi:test rit
//! Which packages the child hosts, and the child's failures as the extractor
//! reports them (FACTEXTRACTIONKIT_SPEC § The Tiny extractor over the child).

use fact_extraction_kit::FactExtractionError;
use model_runtime_kit::mootai_child::MootAIFailure;
use model_runtime_kit::{ModelPackageDescriptor, RuntimeFailure};

use super::*;
use crate::fact_judge_package::{CROSS_ENCODER_ARCHITECTURE, STUB_JUDGE_ARCHITECTURE};
use crate::fact_judge_runtime::BACKEND_ABI;
use crate::OnnxTinyPackage;

fn with(architecture: &str, abi: &str) -> ModelPackageDescriptor {
    let mut value: serde_json::Value = serde_json::from_str(r#"{"packageID":"p","checkpointRevision":"r","assets":[],"tokenizerHash":"","architecture":"","precision":"fp16","backendABI":"","adapterVersion":"a","supportedTaskKinds":["classification"],"languages":["en"],"inputLimit":65536,"outputLimit":0,"installedBytes":2,"estimatedPeakBytes":100}"#).unwrap();
    value["architecture"] = serde_json::json!(architecture);
    value["backendABI"] = serde_json::json!(abi);
    serde_json::from_value(value).unwrap()
}

#[test]
fn mootai_hosts_the_selectors_gliclass_llmlingua_and_the_judges() {
    let rows = [
        ("arctic-cls-multihead-v1", "x", true), ("arctic-finder-member-v1", "x", true), ("gliclass-candle", "x", false), ("gliclass-onnx", "x", true),
        ("llmlingua2-mbert-onnx", "x", true), ("llmlingua2-xlmr-onnx", "x", true),
        (STUB_JUDGE_ARCHITECTURE, BACKEND_ABI, true), (CROSS_ENCODER_ARCHITECTURE, BACKEND_ABI, true),
        (OnnxTinyPackage::ARCHITECTURE, OnnxTinyPackage::BACKEND_ABI, false),
    ];
    for (architecture, abi, hosted) in rows {
        assert_eq!(hosts(&with(architecture, abi)), hosted, "{architecture} {abi}");
    }
}

/// Each child failure as the extractor's error (FACTEXTRACTIONKIT_SPEC § Error answers).
#[test]
fn a_child_failure_is_the_extractors_error() {
    let answered = |code: Option<&str>| MootAIFailure::Answered { code: code.map(String::from), message: "m".into() };
    let rows = [
        (answered(Some("waiting")), FactExtractionError::Unavailable("m".into())),
        (answered(Some("modelOff")), FactExtractionError::Unavailable("m".into())),
        (answered(Some("timedOut")), FactExtractionError::TimedOut("m".into())),
        (answered(Some("needsSubdivision")), FactExtractionError::NeedsSubdivision("m".into())),
        (answered(None), FactExtractionError::InferenceFailed("m".into())),
        (MootAIFailure::Runtime(RuntimeFailure::Cancelled), FactExtractionError::InferenceFailed("mootai request cancelled".into())),
        (MootAIFailure::Runtime(RuntimeFailure::UnavailableBackend),
            FactExtractionError::Unavailable("mootai: unavailableBackend".into())),
        (MootAIFailure::PreviousChildNotExited { process_id: 42, waited_seconds: 5.0 },
            FactExtractionError::Unavailable("mootai: the previous child 42 has not exited 5.0 s after its kill".into())),
        (MootAIFailure::Unavailable("mootai executable is unavailable".into()),
            FactExtractionError::Unavailable("mootai executable is unavailable".into())),
        (MootAIFailure::TimedOut("mootai request deadline exceeded".into()),
            FactExtractionError::TimedOut("mootai request deadline exceeded".into())),
        (MootAIFailure::MalformedResponse("x".into()), FactExtractionError::MalformedResponse("x".into())),
        (MootAIFailure::InferenceFailed("x".into()), FactExtractionError::InferenceFailed("x".into())),
    ];
    for (failure, expected) in rows {
        let name = format!("{failure:?}");
        assert_eq!(into_extraction_error(failure), expected, "{name}");
    }
}
