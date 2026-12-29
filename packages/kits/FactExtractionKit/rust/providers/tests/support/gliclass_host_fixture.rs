use model_runtime_kit::{ModelAsset, ModelPackageDescriptor};
use sha2::{Digest, Sha256};
use std::path::Path;

pub(super) fn empty_descriptor() -> ModelPackageDescriptor {
    let mut descriptor = ModelPackageDescriptor {
        package_id: String::new(), checkpoint_revision: "test".into(), assets: vec![],
        tokenizer_hash: String::new(), architecture: "gliclass-onnx".into(), precision: "fp32".into(),
        backend_abi: "onnx-gliclass-v1".into(), adapter_version: "1".into(),
        supported_task_kinds: ["classification".into()].into(), languages: ["en".into()].into(),
        input_limit: 65536, output_limit: 0, installed_bytes: 0, estimated_peak_bytes: 1,
    };
    descriptor.package_id = descriptor.derived_package_id().unwrap();
    descriptor
}

pub(super) const ONNX_MEMBER: [&str; 3] = ["member_manifest.json", "model.onnx", "tokenizer.json"];

pub(super) fn descriptor(directory: &Path, names: &[&str]) -> ModelPackageDescriptor {
    let assets: Vec<_> = names.iter().map(|name| {
            let path = directory.join(name);
            let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            ModelAsset::new(*name, path.to_str().unwrap(), format!("{:x}", Sha256::digest(&bytes)), bytes.len() as i64)
        }).collect();
    let installed_bytes = assets.iter().map(|asset| asset.bytes).sum();
    let mut descriptor = ModelPackageDescriptor {
        package_id: String::new(), checkpoint_revision: "test".into(), assets,
        tokenizer_hash: String::new(), architecture: "gliclass-onnx".into(), precision: "fp32".into(),
        backend_abi: "onnx-gliclass-v1".into(), adapter_version: "1".into(),
        supported_task_kinds: ["classification".into()].into(), languages: ["en".into()].into(),
        input_limit: 65536, output_limit: 0, installed_bytes, estimated_peak_bytes: installed_bytes * 3 + 1,
    };
    descriptor.package_id = descriptor.derived_package_id().unwrap();
    descriptor
}
