// codechi:test rit
//! Runtime failure and asset verification through the MootAI host's public API.
//! The child speaks the framed protocol without loading a model, so these tests
//! exercise host lifecycle and runtime policy independently of inference.

use super::NuExtractRuntimeBackendFactory;
#[path = "runtime_fact_extractor/mootai_fixture.rs"]
mod mootai_fixture;
use mootai_fixture::{raw_request, request, Fixture};
use fact_extraction_kit::FactExtractionRequest;
use model_runtime_kit::RuntimeFailure;
use std::sync::atomic::AtomicBool;

/// Raw-template generation sends the child the prompt and every work-budget field unchanged.
/// Rust-only: checks runtime-factory forwarding; ModelRuntimeKit's Swift classifierFramesMatchTheGoldenJSON checks codec round-tripping instead.
#[test]
fn a_shaped_frame_carries_the_whole_budget_as_swift_does() {
    let fixture = Fixture::new();
    let mut backend = fixture.backend();
    let body = serde_json::json!({"prompt": "Extract facts about \"Ada\".\nReturn JSON.",
        "maximumInputTokens": 64, "maximumChunks": 3, "maximumFacts": 7,
        "deadlineUnixMilliseconds": 2_000_000_000_000_i64});
    backend.generate(&request(body.clone()), &AtomicBool::new(false)).unwrap();
    let captured = std::fs::read(fixture.directory.path().join("mootai.sh.request")).unwrap();
    let frame: serde_json::Value = serde_json::from_slice(&captured).unwrap();
    assert_eq!(frame["shapedPrompt"], body);
    assert_eq!(fixture.child.child_launches(), 1);
}

/// A missing engine file makes loading unavailable before the child can start.
/// Rust-only: load_in rejects missing assets synchronously; Swift checks them when constructing its Tiny extractor.
#[test]
fn missing_assets_fail_before_a_process_can_start() {
    for filename in ["prefill_b.onnx", "decode_b.onnx.data", "tokenizer.json"] {
        let fixture = Fixture::new();
        std::fs::remove_file(fixture.directory.path().join("tiny").join(filename)).unwrap();
        let result = fixture.factory.load_in(&fixture.child, &fixture.descriptor);
        assert_eq!(fixture.child.child_launches(), 0);
        assert!(matches!(result, Err(RuntimeFailure::UnavailableBackend)),
            "missing {filename} must be refused at load time");
    }
}

/// Construction succeeds while the executable exists; a later launch cannot.
/// Unlike unloading, which permits a new launch, this is an unavailable host.
#[test]
fn an_unavailable_mootai_host_is_unavailable_for_a_raw_template_request() {
    let fixture = Fixture::new();
    let mut backend = fixture.backend();
    std::fs::remove_file(fixture.directory.path().join("mootai.sh")).unwrap();
    assert_eq!(backend.generate(&raw_request(), &AtomicBool::new(false)).unwrap_err(), RuntimeFailure::UnavailableBackend);
    assert_eq!(fixture.child.child_launches(), 0);
}

/// Extraction and raw-template requests take different error-mapping branches.
#[test]
fn an_unavailable_mootai_host_is_unavailable_for_an_extraction_request() {
    let fixture = Fixture::new();
    let mut backend = fixture.backend();
    std::fs::remove_file(fixture.directory.path().join("mootai.sh")).unwrap();
    let extraction = FactExtractionRequest { source_id: "source".into(), source_digest: "digest".into(),
        source_text: "text".into(), eligible_source_spans: vec![], maximum_facts: 4 };
    let request = request(serde_json::to_value(extraction).unwrap());
    assert_eq!(backend.generate(&request, &AtomicBool::new(false)).unwrap_err(), RuntimeFailure::UnavailableBackend);
    assert_eq!(fixture.child.child_launches(), 0);
}

/// A running child keeps its loaded engine, but a new child reads the assets
/// afresh. Once a changed file is detected, restoring it cannot revive this
/// runtime backend: every later generation must remain refused.
#[test]
fn a_file_changed_before_a_new_mootai_launch_fails_that_generation_and_every_later_one() {
    let fixture = Fixture::new();
    let mut backend = fixture.backend();
    let cancelled = AtomicBool::new(false);
    backend.generate(&raw_request(), &cancelled).expect("the first child's files verify");
    assert_eq!(fixture.child.child_launches(), 1);
    std::fs::write(fixture.factory.config.onnx_asset.join("prefill_b.onnx"), b"weighTs").unwrap();
    backend.generate(&raw_request(), &cancelled).expect("no new launch, no new check");
    assert_eq!(fixture.child.child_launches(), 1);
    backend.unload();
    assert!(!fixture.child.is_running());
    assert_eq!(backend.generate(&raw_request(), &cancelled).unwrap_err(), RuntimeFailure::AssetMismatch);
    assert_eq!(fixture.child.child_launches(), 2);
    assert!(!fixture.child.is_running());
    std::fs::write(fixture.factory.config.onnx_asset.join("prefill_b.onnx"), b"weights").unwrap();
    for _ in 0..2 {
        assert_eq!(backend.generate(&raw_request(), &cancelled).unwrap_err(), RuntimeFailure::AssetMismatch);
    }
    assert_eq!(fixture.child.child_launches(), 2);
}

/// Swift twin: `anInvalidIdentityAfterAMootAILaunchIsRefusedAsUnsupportedPackage`.
#[test]
fn an_invalid_identity_after_a_mootai_launch_is_refused_as_unsupported_package() {
    let mut fixture = Fixture::new();
    fixture.descriptor.package_id = "wrong".into();
    let mut backend = fixture.backend();
    let cancelled = AtomicBool::new(false);
    assert_eq!(backend.generate(&raw_request(), &cancelled).unwrap_err(), RuntimeFailure::UnsupportedPackage);
    assert_eq!(fixture.child.child_launches(), 1);
    assert_eq!(backend.generate(&raw_request(), &cancelled).unwrap_err(), RuntimeFailure::UnsupportedPackage);
    assert_eq!(fixture.child.child_launches(), 1);
}
