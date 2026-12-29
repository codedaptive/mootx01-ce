use std::time::Duration;

use fact_extraction_kit::{FactExtractionError, FactExtractionRequest};
use fact_extraction_kit_providers::{NuExtractRuntimeBackendFactory, NuExtractWorkerConfig, OnnxTinyPackage};
use model_runtime_kit::{now_millis, ModelAsset, ModelPackageDescriptor, RuntimeFailure, StructuredGenerationRequest};
use model_runtime_kit::protocol::WorkerResponse;
use serde_json::json;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::tiny_child::{budget, child, client, frame, never};

/// Swift twin: RuntimeFactExtractorEnvelopeTests, "a Tiny cancel is a cancelled generation".
#[test]
fn a_tiny_cancel_is_a_cancelled_generation() {
    let extraction = FactExtractionRequest { source_id: "source".into(), source_digest: "digest".into(),
        source_text: "text".into(), eligible_source_spans: vec![], maximum_facts: 4 };
    for (name, body) in [
        ("raw-template", json!({"prompt": "p", "maximumInputTokens": 64, "maximumChunks": 1,
            "maximumFacts": 4, "deadlineUnixMilliseconds": null})),
        ("extraction", serde_json::to_value(extraction).unwrap()),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        frame(root, "cancelled.bin", WorkerResponse::runtime_failure(1, &RuntimeFailure::Cancelled));
        let mootai = child(root, r#"next; /bin/cat "$0/cancelled.bin"; /bin/cat > /dev/null"#);
        let package = root.join("tiny");
        std::fs::create_dir(&package).unwrap();
        let assets: Vec<_> = [("prefill_b.onnx", b"prefill".as_slice()), ("prefill_b.onnx.data", b"pdata".as_slice()),
            ("decode_b.onnx", b"decode".as_slice()), ("decode_b.onnx.data", b"ddata".as_slice()),
            ("tokenizer.json", b"{}".as_slice())]
            .into_iter().map(|(name, contents)| {
                let path = package.join(name);
                std::fs::write(&path, contents).unwrap();
                let hash = Sha256::digest(contents).iter().map(|byte| format!("{byte:02x}")).collect::<String>();
                ModelAsset::new(name, path.display().to_string(), hash, i64::try_from(contents.len()).unwrap())
            }).collect();
        let installed_bytes = assets.iter().map(|asset| asset.bytes).sum();
        let mut descriptor = ModelPackageDescriptor { package_id: String::new(), checkpoint_revision: "test".into(),
            assets, tokenizer_hash: String::new(), architecture: OnnxTinyPackage::ARCHITECTURE.into(), precision: "onnx".into(),
            backend_abi: OnnxTinyPackage::BACKEND_ABI.into(), adapter_version: "test".into(),
            supported_task_kinds: ["structured-generation".into()].into(), languages: ["en".into()].into(),
            input_limit: 1024, output_limit: 64, installed_bytes, estimated_peak_bytes: installed_bytes };
        descriptor.package_id = descriptor.derived_package_id().unwrap();
        let factory = NuExtractRuntimeBackendFactory { config: NuExtractWorkerConfig::tiny_v1_5(
            &package, package.join("tokenizer.json"), "test", 1024) };
        let mut backend = factory.load_in(&mootai, &descriptor).unwrap();
        let request = StructuredGenerationRequest { request_id: Uuid::new_v4(),
            rendered_input: serde_json::to_vec(&body).unwrap(), maximum_output_tokens: 64,
            deadline_millis: now_millis() + 60_000 };
        assert_eq!(backend.generate(&request, &never()).unwrap_err(), RuntimeFailure::Cancelled, "{name}");
        backend.unload();
    }
}

macro_rules! deadline_case {
    ($name:ident, $deadline:expr, $assertion:expr) => {
        #[test]
        fn $name() {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path();
            frame(root, "answer.bin", WorkerResponse::raw_success(1, "answer".into()));
            let mootai = child(root, r#"next; /bin/sleep 2 </dev/null >/dev/null 2>&1; /bin/cat "$0/answer.bin"; /bin/cat > /dev/null"#);
            let client = client(root, &mootai, Duration::from_secs(1));
            let answer = client.generate_raw("prompt", &budget($deadline), &never());
            $assertion(answer, &mootai);
            client.shutdown();
        }
    };
}

deadline_case!(mootai_shaped_exchange_waits_for_its_deadline, Some(now_millis() + 20_000),
    |answer: Result<String, FactExtractionError>, mootai: &model_runtime_kit::mootai_child::MootAIChild| {
        assert_eq!(answer.unwrap(), "answer");
        assert_eq!(mootai.child_launches(), 1);
        assert!(mootai.is_running());
    });

deadline_case!(mootai_shaped_exchange_without_a_deadline_uses_flat_timeout, None,
    |answer: Result<String, FactExtractionError>, mootai: &model_runtime_kit::mootai_child::MootAIChild| {
        assert!(matches!(answer, Err(FactExtractionError::TimedOut(_))));
        assert!(!mootai.is_running());
    });

#[test]
fn engine_timeout_keeps_the_mootai_child() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    frame(root, "timeout.bin", WorkerResponse { error_code: Some("timedOut".into()),
        ..WorkerResponse::failure(1, "engine deadline") });
    frame(root, "answer.bin", WorkerResponse::raw_success(2, "recovered".into()));
    let mootai = child(root, r#"next; /bin/cat "$0/timeout.bin"; next; /bin/cat "$0/answer.bin"; /bin/cat > /dev/null"#);
    let client = client(root, &mootai, Duration::from_secs(10));
    assert_eq!(client.generate_raw("prompt", &budget(None), &never()),
        Err(FactExtractionError::TimedOut("engine deadline".into())));
    assert!(mootai.is_running());
    assert_eq!(client.generate_raw("prompt", &budget(None), &never()).unwrap(), "recovered");
    assert_eq!(client.launches(), 1);
    assert!(mootai.is_running());
    client.shutdown();
}

#[test]
fn the_tiny_route_reaches_the_child_with_the_hosting_options() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    frame(root, "answer.bin", WorkerResponse::raw_success(1, "{\"age\": []}".into()));
    let mootai = child(root, r#"printf '%s\n' "$@" > "$0/arguments"; next; /bin/cat "$0/answer.bin"; /bin/cat > /dev/null"#);
    let client = client(root, &mootai, Duration::from_secs(10));
    assert_eq!(client.generate_raw("p", &budget(Some(4_000_000_000_000)), &never()).unwrap(), "{\"age\": []}");
    let request: serde_json::Value = serde_json::from_slice(&std::fs::read(root.join("request.json")).unwrap()).unwrap();
    assert_eq!(request["shapedPrompt"], json!({"prompt": "p", "maximumInputTokens": 64,
        "maximumChunks": 1, "maximumFacts": 4, "deadlineUnixMilliseconds": 4_000_000_000_000_i64}));
    let expected = ["--".to_string(), "--onnx-asset".into(), root.join("tiny").display().to_string(),
        "--tokenizer".into(), root.join("tiny/tokenizer.json").display().to_string(),
        "--model-id".into(), "numind/NuExtract-1.5-tiny".into(), "--model-version".into(), "test".into(),
        "--schema-version".into(), "kgfact-extraction-v1".into(), "--maximum-input-characters".into(), "12000".into(),
        "--maximum-facts".into(), "16".into(), "--maximum-new-tokens".into(), "1024".into(),
        "--prefill-tokens".into(), "512".into(), "--extractor-unit".into(), "gpu".into()];
    assert_eq!(std::fs::read_to_string(root.join("arguments")).unwrap(), format!("{}\n", expected.join("\n")));
    assert_eq!(client.launches(), 1);
    client.shutdown();
    assert!(!mootai.is_running());
    assert!(mootai.current_hosting().worker_arguments.is_none());
}
