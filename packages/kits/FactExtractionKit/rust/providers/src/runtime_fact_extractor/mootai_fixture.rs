//! The mootai child fixture shared by the mootai host tests.

use super::NuExtractRuntimeBackendFactory;
use crate::{NuExtractWorkerConfig, OnnxTinyPackage};
use model_runtime_kit::mootai_child::MootAIChild;
use model_runtime_kit::protocol::{write_frame, WorkerResponse};
use model_runtime_kit::{now_millis, ModelAsset, ModelPackageDescriptor, ModelRuntimeBackend, StructuredGenerationRequest};
use sha2::{Digest, Sha256};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use uuid::Uuid;

/// The engine's files and a child executable, with hashes fixed before launch.
pub(super) struct Fixture {
    pub(super) directory: tempfile::TempDir,
    pub(super) child: MootAIChild,
    pub(super) factory: NuExtractRuntimeBackendFactory,
    pub(super) descriptor: ModelPackageDescriptor,
}

impl Fixture {
    pub(super) fn new() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        let executable = root.join("mootai.sh");
        // Each fresh child consumes its request before answering. Request ids
        // continue across launches, so the script copies the id from the frame.
        let script = r#"#!/bin/sh
while :; do
  length=$(dd bs=1 count=4 2>/dev/null | od -An -tu1 | awk 'NF==4{print $1*16777216+$2*65536+$3*256+$4; exit}')
  [ -z "$length" ] && exit 0
  body=$(dd bs=1 count="$length" 2>/dev/null)
  printf '%s' "$body" > "$0.request"
  request=$(printf '%s' "$body" | sed -n 's/.*"requestId":\([0-9]*\).*/\1/p')
  reply=$(sed "s/\"requestId\":0/\"requestId\":$request/" "$0.response")
  size=$(printf '%s' "$reply" | wc -c | tr -d ' ')
  printf "\\$(printf '%03o' $((size/16777216%256)))\\$(printf '%03o' $((size/65536%256)))\\$(printf '%03o' $((size/256%256)))\\$(printf '%03o' $((size%256)))"
  printf '%s' "$reply"
done
"#;
        std::fs::write(&executable, script).unwrap();
        std::fs::set_permissions(&executable, std::fs::Permissions::from_mode(0o700)).unwrap();
        // Use the protocol serializer, rather than a second hand-written
        // envelope, to keep the fixture's response current with the wire API.
        let mut frame = Vec::new();
        write_frame(&mut frame, &WorkerResponse::raw_success(0, "{}".into())).unwrap();
        std::fs::write(root.join("mootai.sh.response"), &frame[4..]).unwrap();
        let package = root.join("tiny");
        std::fs::create_dir(&package).unwrap();
        let assets = [("prefill_b.onnx", "weights"), ("prefill_b.onnx.data", "pdata"), ("decode_b.onnx", "decode"),
            ("decode_b.onnx.data", "ddata"), ("tokenizer.json", "{}")].map(|(name, contents)| {
                std::fs::write(package.join(name), contents).unwrap();
                asset(name, &package.join(name))
            }).to_vec();
        let tokenizer = package.join("tokenizer.json");
        let installed_bytes = assets.iter().map(|asset| asset.bytes).sum();
        let mut descriptor = ModelPackageDescriptor { package_id: String::new(), checkpoint_revision: "test".into(),
            assets, tokenizer_hash: String::new(), architecture: OnnxTinyPackage::ARCHITECTURE.into(), precision: "onnx".into(),
            backend_abi: OnnxTinyPackage::BACKEND_ABI.into(), adapter_version: "test".into(),
            supported_task_kinds: ["structured-generation".into()].into(), languages: ["en".into()].into(),
            input_limit: 1024, output_limit: 64, installed_bytes, estimated_peak_bytes: installed_bytes };
        descriptor.package_id = descriptor.derived_package_id().unwrap();
        let config = NuExtractWorkerConfig::tiny_v1_5(&package, &tokenizer, "test", 1024);
        let child = MootAIChild::new(&executable, vec!["serve".into()], Default::default(), None).unwrap();
        Self { directory, child, factory: NuExtractRuntimeBackendFactory { config }, descriptor }
    }

    pub(super) fn backend(&self) -> Box<dyn ModelRuntimeBackend> {
        self.factory.load_in(&self.child, &self.descriptor).unwrap()
    }
}

pub(super) fn asset(name: &str, path: &Path) -> ModelAsset {
    let bytes = std::fs::read(path).unwrap();
    let sha256 = Sha256::digest(&bytes).iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    ModelAsset::new(name, path.display().to_string(), sha256, i64::try_from(bytes.len()).unwrap())
}

pub(super) fn request(body: serde_json::Value) -> StructuredGenerationRequest {
    StructuredGenerationRequest { request_id: Uuid::new_v4(), rendered_input: serde_json::to_vec(&body).unwrap(),
        maximum_output_tokens: 64, deadline_millis: now_millis() + 60_000 }
}

pub(super) fn raw_request() -> StructuredGenerationRequest {
    request(serde_json::json!({"prompt": "p", "maximumInputTokens": 64, "maximumChunks": 1,
        "maximumFacts": 4, "deadlineUnixMilliseconds": null}))
}
